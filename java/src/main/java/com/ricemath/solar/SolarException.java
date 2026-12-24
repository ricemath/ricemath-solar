package com.ricemath.solar;

import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.*;

/** A native failure with a private copy of every C error detail field.
 * Unsigned C integer fields retain their bit pattern in Java long values.
 * Numerical details are meaningful only when their corresponding bit in set is present.
 */
public final class SolarException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** Native error categories in their C order. */
    public enum Kind {
        /** Success; used only by the status decoder. */ OK,
        /** An input is invalid. */ INVALID_INPUT,
        /** Valid inputs have no finite result. */ NO_VALUE,
        /** A required native pointer was null. */ NULL_POINTER,
        /** The native library caught a panic. */ PANIC,
        /** An unrecognized native failure. */ UNKNOWN_ERROR,
        /** An output of an uncertain call is not available; never a native code. */ UNAVAILABLE_OUTPUT;
        static Kind fromCode(int code) { return code >= 0 && code < UNKNOWN_ERROR.ordinal() ? values()[code] : UNKNOWN_ERROR; }
    }
    /** Copied native kind detail. */
    private final Kind kind;
    /** Copied native position detail. */
    private final int position;
    /** Copied native set detail. */
    private final int set;
    /** Copied native expected detail. */
    private final long expected;
    /** Copied native found detail. */
    private final long found;
    /** Copied native index detail. */
    private final long index;
    /** Copied native expectedValue detail. */
    private final double expectedValue;
    /** Copied native foundValue detail. */
    private final double foundValue;
    /** Copied native field detail. */
    private final String field;
    /** Copied native reason detail. */
    private final String reason;
    SolarException(String why) {
        super(Kind.UNAVAILABLE_OUTPUT + ": " + why);
        kind = Kind.UNAVAILABLE_OUTPUT;
        position = -1;
        set = 0;
        expected = 0;
        found = 0;
        index = 0;
        expectedValue = 0;
        foundValue = 0;
        field = "";
        reason = why;
    }
    SolarException(int code, MemorySegment detail) {
        super(Kind.fromCode(code & 255) + ": " + detail.getString(48) + ": " + detail.getString(80));
        kind = Kind.fromCode(code & 255);
        position = code >= 256 ? (code >>> 8) - 1 : -1;
        set = detail.get(JAVA_INT, 4);
        expected = detail.get(JAVA_LONG, 8);
        found = detail.get(JAVA_LONG, 16);
        index = detail.get(JAVA_LONG, 24);
        expectedValue = detail.get(JAVA_DOUBLE, 32);
        foundValue = detail.get(JAVA_DOUBLE, 40);
        field = detail.getString(48);
        reason = detail.getString(80);
    }
    /** Error category.
     * @return category */
    public Kind kind() { return kind; }
    /** Zero based C argument position, or -1.
     * @return position */
    public int position() { return position; }
    /** Presence bits: 1 expected, 2 found, 4 index, 8 expectedValue, 16 foundValue.
     * @return mask */
    public int set() { return set; }
    /** Expected count, when bit 1 is set.
     * @return unsigned count bits */
    public long expected() { return expected; }
    /** Found count, when bit 2 is set.
     * @return unsigned count bits */
    public long found() { return found; }
    /** Bad element index, when bit 4 is set.
     * @return unsigned index bits */
    public long index() { return index; }
    /** Expected numeric value, when bit 8 is set.
     * @return value */
    public double expectedValue() { return expectedValue; }
    /** Found numeric value, when bit 16 is set.
     * @return value */
    public double foundValue() { return foundValue; }
    /** Core argument or field name.
     * @return name */
    public String field() { return field; }
    /** Native explanation.
     * @return explanation */
    public String reason() { return reason; }
}
