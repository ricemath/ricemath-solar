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
#include "ricemath_solar_mex_table.h"

#define RM_MAX_ARGS 16U
#define RM_ID_LEN 96U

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

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
  char name[RM_ID_LEN];
  if (nlhs > 2) {
    mexErrMsgIdAndTxt("ricemath:solar:nargout", "at most two outputs");
  }
  if (nlhs == 2) {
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
  } else {
    const rm_mex_entry *entry = find_entry(name);
    if (entry != NULL) {
      call_function(entry, nrhs, prhs, nlhs, plhs);
    } else {
      mexErrMsgIdAndTxt("ricemath:solar:unknown", "unknown function %s", name);
    }
  }
}
