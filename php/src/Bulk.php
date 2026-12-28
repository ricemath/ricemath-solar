<?php

declare(strict_types=1);

namespace RiceMath\Solar;

/** One set of statistics of results. A failed row is counted and left out. */
final readonly class BulkSummary
{
    /**
     * @param list<int> $state words that the merge needs; do not use
     */
    public function __construct(
        public int $count,
        public int $failed,
        public float $mean,
        public float $stdDev,
        public bool $hasMin,
        public float $min,
        public int $minRow,
        public bool $hasMax,
        public float $max,
        public int $maxRow,
        public int $stateValid = 0,
        public array $state = [],
    ) {
    }
}

/** The rows below a limit and the rows at or above it. */
final readonly class BulkLimit
{
    public function __construct(public float $limit, public int $below, public int $atOrAbove)
    {
    }
}

/** What statistics to calculate. The default asks for none. */
final readonly class BulkOptions
{
    /**
     * @param list<float> $limits limits for the rows below and at or above
     * @param list<int> $groupIds one group number for each row
     */
    public function __construct(
        public bool $summary = false,
        public array $limits = [],
        public float $histogramLow = 0.0,
        public float $histogramHigh = 0.0,
        public int $histogramBins = 0,
        public int $groups = 0,
        public array $groupIds = [],
        public int $firstRow = 0,
    ) {
    }

    /** Return the bits of the parts: 1 summary, 2 limits, 4 histogram, 8 groups. */
    public function parts(): int
    {
        return ($this->summary ? 1 : 0) | ($this->limits !== [] ? 2 : 0)
            | ($this->histogramBins > 0 ? 4 : 0) | ($this->groups > 0 ? 8 : 0);
    }
}

/** The statistics of a call. They describe the results of the formula, not the uncertainty of the inputs. */
final readonly class BulkStats
{
    /**
     * @param list<BulkLimit> $limits
     * @param list<int> $histogramCounts
     * @param list<BulkSummary> $groups
     */
    public function __construct(
        public int $parts,
        public int $firstRow,
        public BulkSummary $summary,
        public array $limits,
        public float $histogramLow,
        public float $histogramHigh,
        public array $histogramCounts,
        public int $histogramBelow,
        public int $histogramAbove,
        public array $groups,
    ) {
    }
}

/** The result of a bulk call: one value and one status code for each row. */
final readonly class BulkResult
{
    /**
     * @param list<float> $values NaN for a row that failed
     * @param list<int> $status 0 ok, 1 invalid input, 2 no value, 3 other
     */
    public function __construct(public array $values, public array $status, public ?BulkStats $stats = null)
    {
    }
}

/** Bulk calls: one call of the C library runs one function on a whole column. */
final class Bulk
{
    /** Return the number of a function of the bulk table from the name of the plain C function. */
    public static function functionId(string $name): int
    {
        $f = Library::ffi();
        $out = $f->new('uint32_t');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_bulk_function_id($name, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }

        return $out->cdata;
    }

    /**
     * Run a function on every row, with double numbers.
     *
     * @param list<array<float>> $inputs one array for each input; an array of one value is used for every row
     */
    public static function call(string|int $function, array $inputs, int $rows): BulkResult
    {
        return self::run('double', $function, $inputs, $rows, null);
    }

    /**
     * Run a function on every row, with single precision numbers.
     *
     * @param list<array<float>> $inputs one array for each input; an array of one value is used for every row
     */
    public static function callF32(string|int $function, array $inputs, int $rows): BulkResult
    {
        return self::run('float', $function, $inputs, $rows, null);
    }

    /**
     * Run a function on every row, with double numbers, and calculate statistics in the same pass.
     *
     * @param list<array<float>> $inputs
     */
    public static function callStats(string|int $function, array $inputs, int $rows, BulkOptions $options): BulkResult
    {
        return self::run('double', $function, $inputs, $rows, $options);
    }

    /**
     * Run a function on every row, with single precision numbers, and calculate statistics in the same pass.
     *
     * @param list<array<float>> $inputs
     */
    public static function callStatsF32(string|int $function, array $inputs, int $rows, BulkOptions $options): BulkResult
    {
        return self::run('float', $function, $inputs, $rows, $options);
    }

    /** Join the statistics of two parts. Both need the same parts, limits, bins and group count. */
    public static function statsMerge(BulkStats $dst, BulkStats $src): BulkStats
    {
        $f = Library::ffi();
        $keep = [];
        $first = self::statsToC($f, $dst, $keep);
        $second = self::statsToC($f, $src, $keep);
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_bulk_stats_merge(\FFI::addr($first), \FFI::addr($second), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }

        return self::statsFromC($first);
    }

    /** @param list<array<float>> $inputs */
    private static function run(string $type, string|int $function, array $inputs, int $rows, ?BulkOptions $options): BulkResult
    {
        $f = Library::ffi();
        $id = is_string($function) ? self::functionId($function) : $function;
        $count = count($inputs);
        $arrays = [];
        $pointers = $f->new($type . ' *[' . max(1, $count) . ']');
        $lengths = $f->new('uint64_t[' . max(1, $count) . ']');
        foreach (array_values($inputs) as $i => $values) {
            $arrays[$i] = Library::array($type, $values);
            $pointers[$i] = $f->cast($type . ' *', $arrays[$i]);
            $lengths[$i] = count($values);
        }
        $out = $f->new($type . '[' . max(1, $rows) . ']');
        $outs = $f->new($type . ' *[1]');
        $outs[0] = $f->cast($type . ' *', $out);
        $status = $f->new('int32_t[' . max(1, $rows) . ']');
        $detail = $f->new('rm_solar_error_detail');
        $keep = [];
        $stats = $options === null ? null : self::optionsToC($f, $options, $rows, $keep);
        $single = $type === 'float';
        if ($stats === null) {
            $call = $single ? 'rm_solar_bulk_call_f32' : 'rm_solar_bulk_call';
            $code = $f->$call($id, $rows, $pointers, $lengths, $outs, $status, \FFI::addr($detail));
        } else {
            $call = $single ? 'rm_solar_bulk_call_stats_f32' : 'rm_solar_bulk_call_stats';
            $code = $f->$call(
                $id, $rows, $pointers, $lengths, $outs, $status, \FFI::addr($stats), \FFI::addr($detail),
            );
        }
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        $values = [];
        $codes = [];
        for ($i = 0; $i < $rows; $i++) {
            $values[] = $out[$i];
            $codes[] = $status[$i];
        }

        return new BulkResult($values, $codes, $stats === null ? null : self::statsFromC($stats));
    }

    /** @param list<mixed> $keep C memory that must stay alive until the call ends */
    private static function optionsToC(\FFI $f, BulkOptions $options, int $rows, array &$keep): \FFI\CData
    {
        $stats = $f->new('rm_solar_bulk_stats');
        $stats->size = \FFI::sizeof($stats);
        $stats->first_row = $options->firstRow;
        $stats->parts = $options->parts();
        if ($options->limits !== []) {
            $limits = $f->new('rm_solar_limit[' . count($options->limits) . ']');
            foreach (array_values($options->limits) as $i => $limit) {
                $limits[$i]->limit = $limit;
            }
            $keep[] = $limits;
            $stats->limit_count = count($options->limits);
            $stats->limits = $f->cast('rm_solar_limit *', $limits);
        }
        if ($options->histogramBins > 0) {
            $counts = $f->new('uint64_t[' . $options->histogramBins . ']');
            $keep[] = $counts;
            $stats->histogram->low = $options->histogramLow;
            $stats->histogram->high = $options->histogramHigh;
            $stats->histogram->bins = $options->histogramBins;
            $stats->histogram->counts = $f->cast('uint64_t *', $counts);
        }
        if ($options->groups > 0) {
            $groups = $f->new('rm_solar_summary[' . $options->groups . ']');
            $ids = $f->new('uint32_t[' . max(1, count($options->groupIds)) . ']');
            foreach (array_values($options->groupIds) as $i => $id) {
                $ids[$i] = $id;
            }
            array_push($keep, $groups, $ids);
            $stats->group_count = $options->groups;
            $stats->groups = $f->cast('rm_solar_summary *', $groups);
            $stats->id_count = count($options->groupIds);
            $stats->group_ids = $f->cast('uint32_t *', $ids);
        }

        return $stats;
    }

    private static function summaryFromC(\FFI\CData $c): BulkSummary
    {
        $state = [];
        for ($i = 0; $i < 12; $i++) {
            $state[] = $c->state[$i];
        }

        return new BulkSummary(
            $c->count, $c->failed, $c->mean, $c->std_dev, $c->has_min !== 0, $c->min, $c->min_row,
            $c->has_max !== 0, $c->max, $c->max_row, $c->state_valid, $state,
        );
    }

    private static function summaryToC(BulkSummary $summary, \FFI\CData $c): void
    {
        $c->count = $summary->count;
        $c->failed = $summary->failed;
        $c->mean = $summary->mean;
        $c->std_dev = $summary->stdDev;
        $c->has_min = $summary->hasMin ? 1 : 0;
        $c->min = $summary->min;
        $c->min_row = $summary->minRow;
        $c->has_max = $summary->hasMax ? 1 : 0;
        $c->max = $summary->max;
        $c->max_row = $summary->maxRow;
        $c->state_valid = $summary->stateValid;
        foreach ($summary->state as $i => $word) {
            $c->state[$i] = $word;
        }
    }

    private static function statsFromC(\FFI\CData $s): BulkStats
    {
        $limits = [];
        for ($i = 0; $i < $s->limit_count; $i++) {
            $limits[] = new BulkLimit($s->limits[$i]->limit, $s->limits[$i]->below, $s->limits[$i]->at_or_above);
        }
        $counts = [];
        for ($i = 0; $i < $s->histogram->bins; $i++) {
            $counts[] = $s->histogram->counts[$i];
        }
        $groups = [];
        for ($i = 0; $i < $s->group_count; $i++) {
            $groups[] = self::summaryFromC($s->groups[$i]);
        }

        return new BulkStats(
            $s->parts, $s->first_row, self::summaryFromC($s->summary), $limits, $s->histogram->low,
            $s->histogram->high, $counts, $s->histogram->below, $s->histogram->above, $groups,
        );
    }

    /** @param list<mixed> $keep */
    private static function statsToC(\FFI $f, BulkStats $stats, array &$keep): \FFI\CData
    {
        $options = new BulkOptions(
            ($stats->parts & 1) !== 0,
            array_map(static fn (BulkLimit $l): float => $l->limit, $stats->limits),
            $stats->histogramLow,
            $stats->histogramHigh,
            count($stats->histogramCounts),
            count($stats->groups),
            [],
            $stats->firstRow,
        );
        $c = self::optionsToC($f, $options, 0, $keep);
        $c->parts = $stats->parts;
        self::summaryToC($stats->summary, $c->summary);
        foreach ($stats->limits as $i => $limit) {
            $c->limits[$i]->below = $limit->below;
            $c->limits[$i]->at_or_above = $limit->atOrAbove;
        }
        foreach ($stats->histogramCounts as $i => $count) {
            $c->histogram->counts[$i] = $count;
        }
        $c->histogram->below = $stats->histogramBelow;
        $c->histogram->above = $stats->histogramAbove;
        foreach ($stats->groups as $i => $group) {
            self::summaryToC($group, $c->groups[$i]);
        }

        return $c;
    }
}
