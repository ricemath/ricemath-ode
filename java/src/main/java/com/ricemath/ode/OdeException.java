package com.ricemath.ode;

/** Unchecked C library failure with all caller-owned error details. */
public final class OdeException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** Structured detail retained for this failure. */
    private final Ode.ErrorDetail detail;
    /** The error categories defined by the C ABI. */
    public enum Kind {
        /** Invalid input. */ INVALID_INPUT,
        /** Step below time resolution. */ STEP_SIZE_TOO_SMALL,
        /** Step limit. */ TOO_MANY_STEPS,
        /** Non-finite value. */ NON_FINITE_VALUE,
        /** Singular matrix. */ SINGULAR_MATRIX,
        /** Null pointer. */ NULL_POINTER,
        /** Caught panic. */ PANIC,
        /** Unknown variant. */ UNKNOWN_ERROR,
        /** Successful status for errorKind. */ OK
    }
    OdeException(Ode.ErrorDetail detail) {
        super(kindOf(detail.code()) + ": " + detail);
        this.detail = detail;
    }
    static Kind kindOf(int code) {
        int k = code & 255;
        if (k == 0) return Kind.OK;
        return k >= 1 && k <= Kind.values().length ? Kind.values()[k - 1] : Kind.UNKNOWN_ERROR;
    }
    /** Returns the C error category.
     * @return the error category
     */
    public Kind kind() { return kindOf(detail.code()); }
    /** Returns all detail fields, including presence bits and numeric bounds.
     * @return the caller-owned detail value
     */
    public Ode.ErrorDetail detail() { return detail; }
}
