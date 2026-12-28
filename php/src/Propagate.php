<?php

declare(strict_types=1);

namespace RiceMath\Solar;

/** The result of a Propagate call: one value, standard deviation and note for each result. */
final readonly class PropagateResult
{
    /**
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<int> $notes 0 for no note; see noteText()
     * @param list<list<float>>|null $gradient one row for each result, one column for each input
     */
    public function __construct(
        public array $values,
        public array $stdDevs,
        public array $notes,
        public ?array $gradient,
    ) {
    }

    /** Return the text of the note of one result; an empty text for no note. */
    public function noteText(int $result): string
    {
        return $this->notes[$result] === 0 ? '' : Solar::noteText($this->notes[$result]);
    }
}

/** The common part of the Propagate calls. */
final class Propagate
{
    /**
     * @param list<float> $values the value of each input
     * @param list<float> $stdDevs the standard deviation of each input
     * @param list<list<float>>|list<float>|null $corr the correlation matrix (rows, or one flat list); null for none
     * @param list<int> $extra the arguments that are not real numbers
     */
    public static function call(
        string $function,
        int $inputs,
        int $outputs,
        array $values,
        array $stdDevs,
        ?array $corr,
        bool $gradient,
        array $extra,
    ): PropagateResult {
        if (count($values) !== $inputs) {
            throw SolarException::badArgument('values', 'expected ' . $inputs . ' values, found ' . count($values));
        }
        if (count($stdDevs) !== $inputs) {
            throw SolarException::badArgument('stdDevs', 'expected ' . $inputs . ' values, found ' . count($stdDevs));
        }
        $f = Library::ffi();
        $flat = null;
        if ($corr !== null) {
            $flat = [];
            array_walk_recursive($corr, static function (mixed $item) use (&$flat): void {
                $flat[] = $item;
            });
            if (count($flat) !== $inputs * $inputs) {
                throw SolarException::badArgument('corr', 'expected ' . $inputs * $inputs . ' values');
            }
        }
        $outValue = $f->new('double[' . $outputs . ']');
        $outStd = $f->new('double[' . $outputs . ']');
        $outNote = $f->new('int32_t[' . $outputs . ']');
        $outGrad = $gradient ? $f->new('double[' . $outputs * $inputs . ']') : null;
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->$function(
            Library::array('double', $values),
            Library::array('double', $stdDevs),
            $flat === null ? null : Library::array('double', $flat),
            ...$extra,
            ...[$outValue, $outStd, $outNote, $outGrad, \FFI::addr($detail)],
        );
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        $rows = [];
        for ($i = 0; $i < $outputs; $i++) {
            $values[$i] = $outValue[$i];
        }
        $result = ['values' => [], 'stdDevs' => [], 'notes' => []];
        for ($i = 0; $i < $outputs; $i++) {
            $result['values'][] = $outValue[$i];
            $result['stdDevs'][] = $outStd[$i];
            $result['notes'][] = $outNote[$i];
            if ($outGrad !== null) {
                $rows[] = array_map(static fn (int $j): float => $outGrad[$i * $inputs + $j], range(0, $inputs - 1));
            }
        }

        return new PropagateResult($result['values'], $result['stdDevs'], $result['notes'], $outGrad === null ? null : $rows);
    }
}
