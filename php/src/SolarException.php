<?php

declare(strict_types=1);

namespace RiceMath\Solar;

/** The one exception of the package. It has the fields of the error detail of the C library. */
final class SolarException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly int $status = 0,
        public readonly ?int $position = null,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        parent::__construct($message);
    }

    /** Make the exception for a status code of the C library and its error detail. */
    public static function fromDetail(int $status, \FFI\CData $detail): self
    {
        $kind = ErrorKind::tryFrom($status & 255) ?? ErrorKind::UnknownError;
        $position = $status >= 256 ? ($status >> 8) - 1 : null;
        $set = $detail->set;
        $field = \FFI::string($detail->field);
        $reason = \FFI::string($detail->reason);
        $text = $kind->name . ($field === '' ? '' : ': ' . $field) . ($reason === '' ? '' : ': ' . $reason);

        return new self(
            $kind,
            $text,
            $status,
            $position,
            $field,
            $reason,
            ($set & 1) !== 0 ? $detail->expected : null,
            ($set & 2) !== 0 ? $detail->found : null,
            ($set & 4) !== 0 ? $detail->index : null,
            ($set & 8) !== 0 ? $detail->expected_value : null,
            ($set & 16) !== 0 ? $detail->found_value : null,
        );
    }

    /** Make the exception for a wrong argument that PHP finds before the call. */
    public static function badArgument(string $field, string $reason): self
    {
        return new self(ErrorKind::BadArgument, 'BadArgument: ' . $field . ': ' . $reason, 0, null, $field, $reason);
    }
}
