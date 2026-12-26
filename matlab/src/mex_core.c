/* MEX gateway over the ricemath-solar C library. One translation unit; it includes the table.
 * Call: ricemath_solar_mex('version'), ricemath_solar_mex('functions'),
 * ricemath_solar_mex(<name>, <real array>, ...). Inputs broadcast; a single input
 * selects the _f32 export and gives single. A C status throws ricemath:solar:<kind name>.
 */
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_solar.h"
#include "ricemath_solar_bulk.h"
#include "ricemath_solar_mex_table.h"
#include "ricemath_solar_mex_propagate.h"

#define RM_MAX_ARGS 16U
#define RM_ID_LEN 96U
#define RM_MAX_LIMITS 64U
#define RM_MAX_BINS 4096U

/* One call: the inputs, their element counts, the output arrays and the shape. */
typedef struct rm_call {
  const rm_mex_entry *entry;
  const mxArray *const *in;
  size_t count[RM_MAX_ARGS];
  size_t total;
  const void *slices[RM_MAX_ARGS];
  void *owned[RM_MAX_ARGS];
  int single;
  mwSize ndim;
  const mwSize *dims;
  void *data[RM_MAX_ARGS];
} rm_call;

static const rm_mex_entry *find_entry(const char *name)
{
  const size_t n = sizeof rm_mex_table / sizeof rm_mex_table[0];
  for (size_t i = 0; i < n; i++) {
    if (strcmp(rm_mex_table[i].name, name) == 0) {
      return &rm_mex_table[i];
    }
  }
  return NULL;
}

static void functions_command(mxArray *plhs[])
{
  const size_t n = sizeof rm_mex_table / sizeof rm_mex_table[0];
  mxArray *names = mxCreateCellMatrix((mwSize)n, 1);
  for (size_t i = 0; i < n; i++) {
    mxSetCell(names, (mwIndex)i, mxCreateString(rm_mex_table[i].name));
  }
  plhs[0] = names;
}

static double element(const mxArray *a, size_t index)
{
  if (mxIsSingle(a)) {
    const float *p = (const float *)mxGetData(a);
    return (double)p[index];
  }
  return mxGetPr(a)[index];
}

/* Slice storage is a vector, independent of the broadcast shape. */
static void check_slice(const rm_call *c, size_t k)
{
  const mxArray *a = c->in[k];
  if (mxGetNumberOfDimensions(a) != 2U ||
      (mxGetM(a) != 1U && mxGetN(a) != 1U && c->count[k] != 0U) ||
      c->count[k] > UINT32_MAX) {
    mexErrMsgIdAndTxt("ricemath:solar:size", "argument %d must be a vector", (int)k + 1);
  }
  const size_t expected = c->entry->slice_sizes[k];
  if (expected != 0U && c->count[k] != expected) {
    mexErrMsgIdAndTxt("ricemath:solar:size", "argument %d must contain %d elements",
                      (int)k + 1, (int)expected);
  }
}

/* Check the inputs and find the common shape: every non-scalar input has the same size. */
static void check_inputs(rm_call *c)
{
  for (size_t k = 0; k < c->entry->nin; k++) {
    const mxArray *a = c->in[k];
    if (!(mxIsDouble(a) || mxIsSingle(a)) || mxIsComplex(a) || mxIsSparse(a)) {
      mexErrMsgIdAndTxt("ricemath:solar:type", "argument %d must be a real double or single array",
                        (int)k + 1);
    }
    c->count[k] = mxGetNumberOfElements(a);
    c->single = c->single || mxIsSingle(a);
    if ((c->entry->slices & (1U << k)) != 0U) {
      check_slice(c, k);
      continue;
    }
    if (c->count[k] == 1U) {
      continue;
    }
    if (c->dims == NULL) {
      c->dims = mxGetDimensions(a);
      c->ndim = mxGetNumberOfDimensions(a);
      c->total = c->count[k];
    } else if (mxGetNumberOfDimensions(a) != c->ndim ||
               memcmp(mxGetDimensions(a), c->dims, (size_t)c->ndim * sizeof *c->dims) != 0) {
      mexErrMsgIdAndTxt("ricemath:solar:size", "argument %d has a different size", (int)k + 1);
    }
  }
  c->single = c->single && c->entry->f32 != NULL;
}

/* Only numeric fields marked by set are exposed; integer details retain all bits. */
static mxArray *error_detail(int32_t code, const rm_solar_error_detail *d)
{
  const char *fields[] = {"status", "kind_name", "field", "reason", "set"};
  const char *numbers[] = {"expected", "found", "index", "expected_value", "found_value"};
  const uint64_t integers[] = {d->expected, d->found, d->index};
  mxArray *e = mxCreateStructMatrix(1, 1, 5, fields);
  mxSetField(e, 0, "status", mxCreateDoubleScalar((double)code));
  mxSetField(e, 0, "kind_name", mxCreateString(rm_solar_error_kind_name(code)));
  mxSetField(e, 0, "field", mxCreateString(d->field));
  mxSetField(e, 0, "reason", mxCreateString(d->reason));
  mxSetField(e, 0, "set", mxCreateDoubleScalar((double)d->set));
  if (code / 256 != 0) {
    const int field = mxAddField(e, "position");
    mxSetFieldByNumber(e, 0, field, mxCreateDoubleScalar((double)((code >> 8) - 1)));
  }
  for (size_t i = 0; i < 5U; i++) {
    if ((d->set & (1U << i)) == 0U) {
      continue;
    }
    const int field = mxAddField(e, numbers[i]);
    mxArray *value;
    if (i < 3U) {
      value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
      *(uint64_t *)mxGetData(value) = integers[i];
    } else {
      value = mxCreateDoubleScalar(i == 3U ? d->expected_value : d->found_value);
    }
    mxSetFieldByNumber(e, 0, field, value);
  }
  return e;
}

/* Create the output arrays, one per result field, of the common shape. */
static void make_outputs(rm_call *c, mxArray *fieldarrays[])
{
  const mxClassID cls = c->single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
  const mwSize one[2] = {1, 1};
  for (size_t j = 0; j < c->entry->nout; j++) {
    fieldarrays[j] = mxCreateNumericArray(c->dims ? c->ndim : 2, c->dims ? c->dims : one, cls,
                                          mxREAL);
    c->data[j] = mxGetData(fieldarrays[j]);
  }
}

static void store(const rm_call *c, size_t i, const double *out)
{
  for (size_t j = 0; j < c->entry->nout; j++) {
    if (c->single) {
      ((float *)c->data[j])[i] = (float)out[j];
    } else {
      ((double *)c->data[j])[i] = out[j];
    }
  }
}

/* Convert shared vectors once to the precision selected for this call. */
static void prepare_slices(rm_call *c)
{
  for (size_t k = 0; k < c->entry->nin; k++) {
    if ((c->entry->slices & (1U << k)) == 0U) {
      continue;
    }
    const size_t n = c->count[k];
    void *data = mxCalloc(n == 0U ? 1U : n, c->single ? sizeof(float) : sizeof(double));
    for (size_t i = 0; i < n; i++) {
      if (c->single) {
        ((float *)data)[i] = (float)element(c->in[k], i);
      } else {
        ((double *)data)[i] = element(c->in[k], i);
      }
    }
    c->slices[k] = data;
    c->owned[k] = data;
  }
}

static mxArray *run(rm_call *c)
{
  const rm_mex_fn fn = (c->single && c->entry->f32 != NULL) ? c->entry->f32 : c->entry->f64;
  const size_t n = c->dims ? c->total : 1U;
  for (size_t i = 0; i < n; i++) {
    double args[RM_MAX_ARGS];
    double out[RM_MAX_ARGS];
    rm_solar_error_detail d;
    (void)memset(&d, 0, sizeof d);
    for (size_t k = 0; k < c->entry->nin; k++) {
      args[k] = (c->entry->slices & (1U << k)) != 0U ? 0.0 :
        element(c->in[k], c->count[k] == 1U ? 0U : i);
    }
    const int32_t code = fn(args, out, c->slices, c->count, &d);
    if (code != 0) {
      return error_detail(code, &d);
    }
    store(c, i, out);
  }
  return NULL;
}

static void call_function(const rm_mex_entry *entry, int nrhs, const mxArray *prhs[],
                          int nlhs, mxArray *plhs[])
{
  rm_call c;
  mxArray *arrays[RM_MAX_ARGS] = {NULL};
  if ((size_t)nrhs != entry->nin + 1U) {
    mexErrMsgIdAndTxt("ricemath:solar:nargin", "%s takes %d arguments", entry->name,
                      (int)entry->nin);
    return;
  }
  (void)memset(&c, 0, sizeof c);
  c.entry = entry;
  c.in = &prhs[1];
  check_inputs(&c);
  make_outputs(&c, arrays);
  prepare_slices(&c);
  mxArray *failure = run(&c);
  for (size_t k = 0; k < entry->nin; k++) {
    if (c.slices[k] != NULL) {
      mxFree(c.owned[k]);
    }
  }
  if (failure != NULL) {
    for (size_t j = 0; j < entry->nout; j++) {
      mxDestroyArray(arrays[j]);
    }
    if (nlhs < 2) {
      char id[RM_ID_LEN];
      char *kind = mxArrayToString(mxGetField(failure, 0, "kind_name"));
      (void)snprintf(id, sizeof id, "ricemath:solar:%s", kind);
      mxFree(kind);
      mxDestroyArray(failure);
      mexErrMsgIdAndTxt(id, "C call failed; use ricemath.solar for error details");
    }
    plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
    mxDestroyArray(plhs[1]);
    plhs[1] = failure;
    return;
  }
  if (entry->fields == NULL) {
    plhs[0] = arrays[0];
    return;
  }
  plhs[0] = mxCreateStructMatrix(1, 1, (int)entry->nout, entry->fields);
  for (size_t j = 0; j < entry->nout; j++) {
    mxSetFieldByNumber(plhs[0], 0, (int)j, arrays[j]);
  }
}

static const rm_prop_entry *find_prop(const char *name)
{
  const size_t n = sizeof rm_prop_table / sizeof rm_prop_table[0];
  for (size_t i = 0; i < n; i++) {
    if (strcmp(rm_prop_table[i].name, name) == 0) {
      return &rm_prop_table[i];
    }
  }
  return NULL;
}

static mxArray *name_cells(const char *const *names, size_t n)
{
  mxArray *cells = mxCreateCellMatrix(1, (mwSize)n);
  for (size_t i = 0; i < n; i++) {
    mxSetCell(cells, (mwIndex)i, mxCreateString(names[i]));
  }
  return cells;
}

/* propagate_info: the inputs, outputs and argument layout of the measured call of a function. */
static void propagate_info(int nrhs, const mxArray *prhs[], mxArray *plhs[])
{
  char name[RM_ID_LEN];
  if (nrhs != 2 || !mxIsChar(prhs[1]) || mxGetString(prhs[1], name, sizeof name) != 0) {
    mexErrMsgIdAndTxt("ricemath:solar:nargin", "propagate_info takes a function name");
  }
  const rm_prop_entry *e = find_prop(name);
  if (e == NULL) {
    mexErrMsgIdAndTxt("ricemath:solar:unknown", "%s has no measured form", name);
    return;
  }
  const char *fields[] = {"inputs", "outputs", "nargs", "backtrack_arg", "vectors"};
  mxArray *info = mxCreateStructMatrix(1, 1, 5, fields);
  mxSetField(info, 0, "inputs", name_cells(e->inputs, e->nin));
  mxSetField(info, 0, "outputs", name_cells(e->outputs, e->nout));
  mxSetField(info, 0, "nargs", mxCreateDoubleScalar((double)e->nargs));
  mxSetField(info, 0, "backtrack_arg", mxCreateDoubleScalar((double)e->backtrack_arg));
  mxSetField(info, 0, "vectors", mxCreateDoubleScalar((double)e->vectors));
  plhs[0] = info;
}

/* propagate, name, value, std_dev, backtrack: value and std_dev are real double vectors. */
static void propagate_call(int nrhs, const mxArray *prhs[], int nlhs, mxArray *plhs[])
{
  char name[RM_ID_LEN];
  if (nrhs != 5 || !mxIsChar(prhs[1]) || mxGetString(prhs[1], name, sizeof name) != 0) {
    mexErrMsgIdAndTxt("ricemath:solar:nargin", "propagate takes name, value, std_dev, backtrack");
  }
  const rm_prop_entry *e = find_prop(name);
  if (e == NULL) {
    mexErrMsgIdAndTxt("ricemath:solar:unknown", "%s has no measured form", name);
    return;
  }
  for (int k = 2; k < 4; k++) {
    if (!mxIsDouble(prhs[k]) || mxIsComplex(prhs[k]) || mxIsSparse(prhs[k]) ||
        mxGetNumberOfElements(prhs[k]) != e->nin) {
      mexErrMsgIdAndTxt("ricemath:solar:size", "value and std_dev need %d real doubles",
                        (int)e->nin);
    }
  }
  double out_value[RM_MAX_ARGS] = {0.0};
  double out_std[RM_MAX_ARGS] = {0.0};
  int32_t out_note[RM_MAX_ARGS] = {0};
  double grad[RM_MAX_ARGS * RM_MAX_ARGS] = {0.0};
  rm_solar_error_detail d;
  (void)memset(&d, 0, sizeof d);
  const int32_t code = e->fn(mxGetPr(prhs[2]), mxGetPr(prhs[3]), (int32_t)mxGetScalar(prhs[4]),
                             out_value, out_std, out_note, grad, &d);
  if (code != 0) {
    mxArray *failure = error_detail(code, &d);
    plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
    if (nlhs < 2) {
      mxDestroyArray(failure);
      mexErrMsgIdAndTxt("ricemath:solar:invalid_input", "C call failed; use two outputs");
      return;
    }
    mxDestroyArray(plhs[1]);
    plhs[1] = failure;
    return;
  }
  const char *fields[] = {"value", "std_dev", "note", "gradient", "text"};
  mxArray *r = mxCreateStructMatrix(1, 1, 5, fields);
  mxArray *text = mxCreateCellMatrix(1, (mwSize)e->nout);
  mxArray *v = mxCreateDoubleMatrix(1, (mwSize)e->nout, mxREAL);
  mxArray *s = mxCreateDoubleMatrix(1, (mwSize)e->nout, mxREAL);
  mxArray *t = mxCreateDoubleMatrix(1, (mwSize)e->nout, mxREAL);
  mxArray *g = mxCreateDoubleMatrix((mwSize)e->nout, (mwSize)e->nin, mxREAL);
  for (size_t j = 0; j < e->nout; j++) {
    mxGetPr(v)[j] = out_value[j];
    mxGetPr(s)[j] = out_std[j];
    mxGetPr(t)[j] = (double)out_note[j];
    const char *note_text = rm_solar_note_text(out_note[j]);
    mxSetCell(text, (mwIndex)j, mxCreateString(note_text != NULL ? note_text : ""));
    for (size_t i = 0; i < e->nin; i++) {
      mxGetPr(g)[j + i * e->nout] = grad[j * e->nin + i];
    }
  }
  mxSetField(r, 0, "value", v);
  mxSetField(r, 0, "std_dev", s);
  mxSetField(r, 0, "note", t);
  mxSetField(r, 0, "gradient", g);
  mxSetField(r, 0, "text", text);
  plhs[0] = r;
}

#define RM_BULK_MAX_INPUTS 8U

static unsigned long bulk_calls_made = 0UL;

typedef struct {
  const double *in[RM_BULK_MAX_INPUTS];
  uint64_t lengths[RM_BULK_MAX_INPUTS];
  const mwSize *dims;
  mwSize ndim;
  size_t rows;
} rm_bulk_args;

/* Check the input arrays and find the common shape. */
static void bulk_inputs(int nrhs, const mxArray *prhs[], size_t first, rm_bulk_args *b)
{
  for (size_t k = 0; k < (size_t)nrhs - first; k++) {
    const mxArray *a = prhs[k + first];
    if (!mxIsDouble(a) || mxIsComplex(a) || mxIsSparse(a)) {
      mexErrMsgIdAndTxt("ricemath:solar:type", "argument %d must be a real double array",
                        (int)(k + first));
    }
    b->lengths[k] = (uint64_t)mxGetNumberOfElements(a);
    b->in[k] = mxGetNumberOfElements(a) > 0U ? mxGetPr(a) : NULL;
    if (b->lengths[k] == 1U) {
      continue;
    }
    if (b->dims == NULL) {
      b->dims = mxGetDimensions(a);
      b->ndim = mxGetNumberOfDimensions(a);
      b->rows = mxGetNumberOfElements(a);
    } else if (mxGetNumberOfDimensions(a) != b->ndim ||
               memcmp(mxGetDimensions(a), b->dims, (size_t)b->ndim * sizeof *b->dims) != 0) {
      mexErrMsgIdAndTxt("ricemath:solar:size", "argument %d has a different size",
                        (int)(k + first));
    }
  }
}

/* bulk, name, in1, ...: one call of the C library for the whole column. An input with one element
 * is used for every row; every other input has the size of the first one that is not scalar.
 * The results are the values (NaN for a bad row) and the int32 status of each row. */
static void bulk_command(int nrhs, const mxArray *prhs[], int nlhs, mxArray *plhs[])
{
  char name[RM_ID_LEN];
  if (nrhs < 2 || !mxIsChar(prhs[1]) || mxGetString(prhs[1], name, sizeof name) != 0 ||
      (size_t)nrhs - 2U > RM_BULK_MAX_INPUTS) {
    mexErrMsgIdAndTxt("ricemath:solar:nargin", "bulk takes a name and at most 8 inputs");
  }
  rm_bulk_args b = {{NULL}, {1U, 1U, 1U, 1U, 1U, 1U, 1U, 1U}, NULL, 2, 1U};
  bulk_inputs(nrhs, prhs, 2U, &b);
  const mwSize *dims = b.dims;
  const mwSize ndim = b.ndim;
  const size_t rows = b.rows;
  const double *const *in = b.in;
  const uint64_t *lengths = b.lengths;
  const mwSize scalar_dims[2] = {1, 1};
  uint32_t id = 0U;
  if (rm_solar_bulk_function_id(name, &id, NULL) != 0) {
    mexErrMsgIdAndTxt("ricemath:solar:unknown", "unknown function %s", name);
  }
  mxArray *values = mxCreateNumericArray(ndim, dims != NULL ? dims : scalar_dims, mxDOUBLE_CLASS,
                                         mxREAL);
  mxArray *codes = mxCreateNumericArray(ndim, dims != NULL ? dims : scalar_dims, mxINT32_CLASS,
                                        mxREAL);
  double *const outputs[1] = {rows > 0U ? mxGetPr(values) : NULL};
  bulk_calls_made++;
  const int32_t code = rm_solar_bulk_call(id, (uint64_t)rows, in, lengths, outputs,
                                          rows > 0U ? (int32_t *)mxGetData(codes) : NULL, NULL);
  if (code != 0) {
    mxDestroyArray(values);
    mxDestroyArray(codes);
    mexErrMsgIdAndTxt("ricemath:solar:size", "the inputs do not fit the function %s", name);
    return;
  }
  plhs[0] = values;
  if (nlhs >= 2) {
    mxDestroyArray(plhs[1]);
    plhs[1] = codes;
  } else {
    mxDestroyArray(codes);
  }
}

/* ---- Statistics of a bulk call. The C library calculates them (rm_solar_bulk_call_stats); this
 * code only moves the numbers between the C structure and MATLAB structs. ---- */
#define RM_PART_SUMMARY 1U
#define RM_PART_LIMITS 2U
#define RM_PART_HISTOGRAM 4U

static mxArray *scalar_u64(uint64_t v) { return mxCreateDoubleScalar((double)v); }

static const mxArray *field_of(const mxArray *s, const char *name)
{
  const mxArray *f = mxIsStruct(s) ? mxGetField(s, 0, name) : NULL;
  if (f == NULL) {
    mexErrMsgIdAndTxt("ricemath:solar:stats", "the statistics have no field %s", name);
  }
  return f;
}

static double real_of(const mxArray *s, const char *name)
{
  const mxArray *f = field_of(s, name);
  if (!mxIsDouble(f) || mxGetNumberOfElements(f) < 1U) {
    mexErrMsgIdAndTxt("ricemath:solar:stats", "field %s must be a double", name);
  }
  return mxGetPr(f)[0];
}

static mxArray *summary_to_mx(const rm_solar_summary *s)
{
  const char *names[] = {"count", "failed", "mean", "std_dev", "min_row", "min", "max_row", "max",
                         "state"};
  mxArray *r = mxCreateStructMatrix(1, 1, 9, names);
  mxSetField(r, 0, "count", scalar_u64(s->count));
  mxSetField(r, 0, "failed", scalar_u64(s->failed));
  mxSetField(r, 0, "mean", mxCreateDoubleScalar(s->mean));
  mxSetField(r, 0, "std_dev", mxCreateDoubleScalar(s->std_dev));
  mxSetField(r, 0, "min_row",
             s->has_min != 0U ? scalar_u64(s->min_row) : mxCreateDoubleScalar(mxGetNaN()));
  mxSetField(r, 0, "min", mxCreateDoubleScalar(s->has_min != 0U ? s->min : mxGetNaN()));
  mxSetField(r, 0, "max_row",
             s->has_max != 0U ? scalar_u64(s->max_row) : mxCreateDoubleScalar(mxGetNaN()));
  mxSetField(r, 0, "max", mxCreateDoubleScalar(s->has_max != 0U ? s->max : mxGetNaN()));
  const mwSize dims[2] = {1, (mwSize)sizeof *s};
  mxArray *raw = mxCreateNumericArray(2, dims, mxUINT8_CLASS, mxREAL);
  memcpy(mxGetData(raw), s, sizeof *s);
  mxSetField(r, 0, "state", raw);
  return r;
}

static mxArray *column(size_t n)
{
  return mxCreateDoubleMatrix((mwSize)n, 1, mxREAL);
}

static mxArray *limits_to_mx(const rm_solar_bulk_stats *st)
{
  const char *names[] = {"limit", "below", "at_or_above"};
  const size_t n = (size_t)st->limit_count;
  mxArray *r = mxCreateStructMatrix(1, 1, 3, names);
  mxArray *a = column(n);
  mxArray *b = column(n);
  mxArray *c = column(n);
  for (size_t i = 0; i < n; i++) {
    mxGetPr(a)[i] = st->limits[i].limit;
    mxGetPr(b)[i] = (double)st->limits[i].below;
    mxGetPr(c)[i] = (double)st->limits[i].at_or_above;
  }
  mxSetField(r, 0, "limit", a);
  mxSetField(r, 0, "below", b);
  mxSetField(r, 0, "at_or_above", c);
  return r;
}

static mxArray *histogram_to_mx(const rm_solar_histogram *h)
{
  const char *names[] = {"low", "high", "bins", "counts", "below", "above"};
  mxArray *r = mxCreateStructMatrix(1, 1, 6, names);
  mxArray *c = column((size_t)h->bins);
  for (size_t i = 0; i < (size_t)h->bins; i++) {
    mxGetPr(c)[i] = (double)h->counts[i];
  }
  mxSetField(r, 0, "low", mxCreateDoubleScalar(h->low));
  mxSetField(r, 0, "high", mxCreateDoubleScalar(h->high));
  mxSetField(r, 0, "bins", scalar_u64(h->bins));
  mxSetField(r, 0, "counts", c);
  mxSetField(r, 0, "below", scalar_u64(h->below));
  mxSetField(r, 0, "above", scalar_u64(h->above));
  return r;
}

static mxArray *stats_to_mx(const rm_solar_bulk_stats *st)
{
  const char *names[] = {"parts", "first_row", "summary", "limits", "histogram"};
  mxArray *r = mxCreateStructMatrix(1, 1, 5, names);
  mxSetField(r, 0, "parts", mxCreateDoubleScalar((double)st->parts));
  mxSetField(r, 0, "first_row", scalar_u64(st->first_row));
  mxSetField(r, 0, "summary",
             (st->parts & RM_PART_SUMMARY) != 0U ? summary_to_mx(&st->summary)
                                                 : mxCreateDoubleMatrix(0, 0, mxREAL));
  mxSetField(r, 0, "limits",
             (st->parts & RM_PART_LIMITS) != 0U ? limits_to_mx(st)
                                                : mxCreateDoubleMatrix(0, 0, mxREAL));
  mxSetField(r, 0, "histogram",
             (st->parts & RM_PART_HISTOGRAM) != 0U ? histogram_to_mx(&st->histogram)
                                                   : mxCreateDoubleMatrix(0, 0, mxREAL));
  return r;
}

/* The arrays of a structure that stats_from_mx fills. */
typedef struct {
  rm_solar_limit limits[RM_MAX_LIMITS];
  uint64_t counts[RM_MAX_BINS];
} rm_stats_store;

static void summary_from_mx(const mxArray *s, rm_solar_summary *out)
{
  const mxArray *raw = field_of(s, "state");
  if (!mxIsUint8(raw) || mxGetNumberOfElements(raw) != sizeof *out) {
    mexErrMsgIdAndTxt("ricemath:solar:stats", "the summary state is not valid");
  }
  memcpy(out, mxGetData(raw), sizeof *out);
}

static void limits_from_mx(const mxArray *l, rm_solar_bulk_stats *st, rm_stats_store *store)
{
  const size_t n = mxGetNumberOfElements(field_of(l, "limit"));
  if (n > RM_MAX_LIMITS) {
    mexErrMsgIdAndTxt("ricemath:solar:stats", "at most %d limits", (int)RM_MAX_LIMITS);
  }
  for (size_t i = 0; i < n; i++) {
    store->limits[i].limit = mxGetPr(field_of(l, "limit"))[i];
    store->limits[i].below = (uint64_t)mxGetPr(field_of(l, "below"))[i];
    store->limits[i].at_or_above = (uint64_t)mxGetPr(field_of(l, "at_or_above"))[i];
  }
  st->limit_count = (uint64_t)n;
  st->limits = store->limits;
}

static void histogram_from_mx(const mxArray *h, rm_solar_bulk_stats *st, rm_stats_store *store)
{
  rm_solar_histogram *o = &st->histogram;
  o->low = real_of(h, "low");
  o->high = real_of(h, "high");
  o->bins = (uint64_t)real_of(h, "bins");
  o->below = (uint64_t)real_of(h, "below");
  o->above = (uint64_t)real_of(h, "above");
  if (o->bins > RM_MAX_BINS || mxGetNumberOfElements(field_of(h, "counts")) != o->bins) {
    mexErrMsgIdAndTxt("ricemath:solar:stats", "at most %d bins", (int)RM_MAX_BINS);
  }
  for (size_t i = 0; i < (size_t)o->bins; i++) {
    store->counts[i] = (uint64_t)mxGetPr(field_of(h, "counts"))[i];
  }
  o->counts = store->counts;
}

static void stats_from_mx(const mxArray *x, rm_solar_bulk_stats *st, rm_stats_store *store)
{
  memset(st, 0, sizeof *st);
  st->size = sizeof *st;
  st->parts = (uint32_t)real_of(x, "parts");
  st->first_row = (uint64_t)real_of(x, "first_row");
  if ((st->parts & RM_PART_SUMMARY) != 0U) {
    summary_from_mx(field_of(x, "summary"), &st->summary);
  }
  if ((st->parts & RM_PART_LIMITS) != 0U) {
    limits_from_mx(field_of(x, "limits"), st, store);
  }
  if ((st->parts & RM_PART_HISTOGRAM) != 0U) {
    histogram_from_mx(field_of(x, "histogram"), st, store);
  }
}

/* bulk_stats, name, options, in1, ...: as bulk, with statistics. options is a struct with
 * summary, limits, histogram ([low high bins] or empty), first_row and values. The results are
 * the values (empty when values is false), the status and the statistics. */
static void bulk_stats_command(int nrhs, const mxArray *prhs[], int nlhs, mxArray *plhs[])
{
  char name[RM_ID_LEN];
  if (nrhs < 3 || !mxIsChar(prhs[1]) || mxGetString(prhs[1], name, sizeof name) != 0 ||
      !mxIsStruct(prhs[2]) || (size_t)nrhs - 3U > RM_BULK_MAX_INPUTS || nlhs < 3) {
    mexErrMsgIdAndTxt("ricemath:solar:nargin", "bulk_stats takes a name, options and inputs");
  }
  rm_bulk_args b = {{NULL}, {1U, 1U, 1U, 1U, 1U, 1U, 1U, 1U}, NULL, 2, 1U};
  bulk_inputs(nrhs, prhs, 3U, &b);
  uint32_t id = 0U;
  if (rm_solar_bulk_function_id(name, &id, NULL) != 0) {
    mexErrMsgIdAndTxt("ricemath:solar:unknown", "unknown function %s", name);
  }
  static rm_stats_store store;
  rm_solar_bulk_stats st;
  memset(&st, 0, sizeof st);
  st.size = sizeof st;
  st.first_row = (uint64_t)real_of(prhs[2], "first_row");
  const mxArray *lim = field_of(prhs[2], "limits");
  const mxArray *hist = field_of(prhs[2], "histogram");
  if (real_of(prhs[2], "summary") != 0.0) {
    st.parts |= RM_PART_SUMMARY;
  }
  if (mxGetNumberOfElements(lim) > 0U) {
    if (mxGetNumberOfElements(lim) > RM_MAX_LIMITS) {
      mexErrMsgIdAndTxt("ricemath:solar:stats", "at most %d limits", (int)RM_MAX_LIMITS);
    }
    st.parts |= RM_PART_LIMITS;
    st.limit_count = (uint64_t)mxGetNumberOfElements(lim);
    st.limits = store.limits;
    memset(store.limits, 0, sizeof store.limits);
    for (size_t i = 0; i < mxGetNumberOfElements(lim); i++) {
      store.limits[i].limit = mxGetPr(lim)[i];
    }
  }
  if (mxGetNumberOfElements(hist) > 0U) {
    if (mxGetNumberOfElements(hist) != 3U || mxGetPr(hist)[2] > (double)RM_MAX_BINS) {
      mexErrMsgIdAndTxt("ricemath:solar:stats", "histogram is [low high bins], bins at most %d",
                        (int)RM_MAX_BINS);
    }
    st.parts |= RM_PART_HISTOGRAM;
    st.histogram.low = mxGetPr(hist)[0];
    st.histogram.high = mxGetPr(hist)[1];
    st.histogram.bins = (uint64_t)mxGetPr(hist)[2];
    memset(store.counts, 0, sizeof store.counts);
    st.histogram.counts = store.counts;
  }
  const mwSize scalar_dims[2] = {1, 1};
  const int want = real_of(prhs[2], "values") != 0.0;
  const mwSize *dims = b.dims != NULL ? b.dims : scalar_dims;
  mxArray *values = want ? mxCreateNumericArray(b.ndim, dims, mxDOUBLE_CLASS, mxREAL)
                         : mxCreateDoubleMatrix(0, 0, mxREAL);
  mxArray *codes = mxCreateNumericArray(b.ndim, dims, mxINT32_CLASS, mxREAL);
  double *const outputs[1] = {(want && b.rows > 0U) ? mxGetPr(values) : NULL};
  bulk_calls_made++;
  const int32_t code = rm_solar_bulk_call_stats(id, (uint64_t)b.rows, b.in, b.lengths, outputs,
                                                b.rows > 0U ? (int32_t *)mxGetData(codes) : NULL,
                                                &st, NULL);
  if (code != 0) {
    mxDestroyArray(values);
    mxDestroyArray(codes);
    mexErrMsgIdAndTxt("ricemath:solar:size", "the inputs do not fit the function %s", name);
    return;
  }
  plhs[0] = values;
  mxDestroyArray(plhs[1]);
  plhs[1] = codes;
  plhs[2] = stats_to_mx(&st);
}

/* bulk_merge, a, b: add the statistics b to a in the C library. */
static void bulk_merge_command(int nrhs, const mxArray *prhs[], mxArray *plhs[])
{
  if (nrhs != 3) {
    mexErrMsgIdAndTxt("ricemath:solar:nargin", "bulk_merge takes two statistics");
  }
  static rm_stats_store store_a;
  static rm_stats_store store_b;
  rm_solar_bulk_stats a;
  rm_solar_bulk_stats b;
  stats_from_mx(prhs[1], &a, &store_a);
  stats_from_mx(prhs[2], &b, &store_b);
  if (rm_solar_bulk_stats_merge(&a, &b, NULL) != 0) {
    mexErrMsgIdAndTxt("ricemath:solar:stats", "the two statistics do not have the same shape");
  }
  plhs[0] = stats_to_mx(&a);
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
  char name[RM_ID_LEN];
  if (nlhs > 3) {
    mexErrMsgIdAndTxt("ricemath:solar:nargout", "at most three outputs");
  }
  if (nlhs >= 2) {
    plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL);
  }
  if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
    mexErrMsgIdAndTxt("ricemath:solar:nargin", "the first argument is a command or function name");
  }
  if (nrhs != 1 && (strcmp(name, "version") == 0 || strcmp(name, "functions") == 0)) {
    mexErrMsgIdAndTxt("ricemath:solar:nargin", "commands take no arguments");
  }
  if (strcmp(name, "version") == 0) {
    plhs[0] = mxCreateString(rm_solar_version());
  } else if (strcmp(name, "functions") == 0) {
    functions_command(plhs);
  } else if (strcmp(name, "bulk") == 0) {
    bulk_command(nrhs, prhs, nlhs, plhs);
  } else if (strcmp(name, "bulk_stats") == 0) {
    bulk_stats_command(nrhs, prhs, nlhs, plhs);
  } else if (strcmp(name, "bulk_merge") == 0) {
    bulk_merge_command(nrhs, prhs, plhs);
  } else if (strcmp(name, "bulk_calls") == 0) {
    plhs[0] = mxCreateDoubleScalar((double)bulk_calls_made);
  } else if (strcmp(name, "propagate_info") == 0) {
    propagate_info(nrhs, prhs, plhs);
  } else if (strcmp(name, "propagate") == 0) {
    propagate_call(nrhs, prhs, nlhs, plhs);
  } else {
    const rm_mex_entry *entry = find_entry(name);
    if (entry != NULL) {
      call_function(entry, nrhs, prhs, nlhs, plhs);
    } else {
      mexErrMsgIdAndTxt("ricemath:solar:unknown", "unknown function %s", name);
    }
  }
}
