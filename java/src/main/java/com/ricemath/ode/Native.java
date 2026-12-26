package com.ricemath.ode;

import java.lang.foreign.*;
import java.lang.invoke.*;
import java.nio.file.*;
import java.io.*;
import java.util.*;

final class Native {
    private Native() {}
    static final ValueLayout.OfDouble D = ValueLayout.JAVA_DOUBLE;
    static final ValueLayout.OfFloat F = ValueLayout.JAVA_FLOAT;
    static final ValueLayout.OfInt I = ValueLayout.JAVA_INT;
    static final ValueLayout.OfLong L = ValueLayout.JAVA_LONG;
    static final ValueLayout.OfByte B = ValueLayout.JAVA_BYTE;
    static final AddressLayout P = ValueLayout.ADDRESS;
    static final ValueLayout Z = (ValueLayout) Linker.nativeLinker().canonicalLayouts().get("size_t");
    static final Linker LINKER = Linker.nativeLinker();
    static MemoryLayout struct(MemoryLayout... fields) {
        var parts = new ArrayList<MemoryLayout>();
        long offset = 0, alignment = 1;
        for (var f : fields) {
            long pad = Math.floorMod(-offset, f.byteAlignment());
            if (pad != 0) parts.add(MemoryLayout.paddingLayout(pad));
            parts.add(f); offset += pad + f.byteSize();
            alignment = Math.max(alignment, f.byteAlignment());
        }
        long pad = Math.floorMod(-offset, alignment);
        if (pad != 0) parts.add(MemoryLayout.paddingLayout(pad));
        return MemoryLayout.structLayout(parts.toArray(MemoryLayout[]::new));
    }
    static long offset(MemoryLayout s, int i) {
        return s.byteOffset(MemoryLayout.PathElement.groupElement(i));
    }
    static long size(MemorySegment s, long offset) {
        return Z.byteSize() == 8 ? s.get(L, offset) : Integer.toUnsignedLong(s.get(I, offset));
    }
    static Object sizeArg(long x) {
        if (x < 0 || (Z.byteSize() == 4 && x > 0xffffffffL))
            throw new IllegalArgumentException("size_t out of range: " + x);
        if (Z.byteSize() == 8) return Long.valueOf(x);
        return Integer.valueOf((int)x);
    }
    static void putSize(MemorySegment s, long off, long v) {
        sizeArg(v);
        if (Z.byteSize() == 8) s.set(L, off, v); else s.set(I, off, (int)v);
    }
    // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
    @SuppressWarnings("restricted")
    static SymbolLookup load() {
        String name = System.mapLibraryName("ricemath_ode_capi");
        String prop = System.getProperty("ricemath.ode.lib");
        String env = System.getenv("RICEMATH_ODE_LIB");
        var failures = new ArrayList<Throwable>();
        for (String candidate : new String[]{prop, env}) {
            if (candidate == null || candidate.isBlank()) continue;
            try { return SymbolLookup.libraryLookup(Path.of(candidate), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        }
        try {
            SymbolLookup jar = loadFromJar(System.getProperty("os.name", ""), System.getProperty("os.arch", ""));
            if (jar != null) return jar;
        } catch (UnsatisfiedLinkError e) { failures.add(e); }
        try {
            System.loadLibrary("ricemath_ode_capi");
            return SymbolLookup.loaderLookup();
        } catch (UnsatisfiedLinkError e) { failures.add(e); }
        var error = new UnsatisfiedLinkError("Set -Dricemath.ode.lib=/path/" + name
            + " or RICEMATH_ODE_LIB; expected " + name + " for platform "
            + System.getProperty("os.name", "") + "-" + System.getProperty("os.arch", ""));
        failures.forEach(error::addSuppressed);
        throw error;
    }
    /** Platform folder name such as linux-x86_64, or null for an unknown operating system or architecture. */
    static String platform(String osName, String osArch) {
        String os = osName.toLowerCase(Locale.ROOT), arch = osArch.toLowerCase(Locale.ROOT);
        String o = os.startsWith("linux") ? "linux" : os.startsWith("mac") || os.startsWith("darwin") ? "macos"
            : os.startsWith("windows") ? "windows" : null;
        String a = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64"
            : arch.equals("aarch64") || arch.equals("arm64") ? "aarch64" : null;
        return o == null || a == null ? null : o + "-" + a;
    }
    /** Library file name for a platform folder. */
    static String fileName(String platform) {
        String file = "ricemath_ode_capi";
        if (platform.startsWith("windows")) return file + ".dll";
        return "lib" + file + (platform.startsWith("macos") ? ".dylib" : ".so");
    }
    /** Loads native/&lt;os&gt;-&lt;arch&gt;/&lt;file&gt; from the jar; null when the jar holds no native folder at all. */
    // FFM boundary: the extracted library lives in a private folder that is removed at exit.
    @SuppressWarnings("restricted")
    static SymbolLookup loadFromJar(String osName, String osArch) {
        String platform = platform(osName, osArch);
        String shown = platform != null ? platform : osName + "-" + osArch;
        String resource = platform == null ? null : "/native/" + platform + "/" + fileName(platform);
        try (InputStream stream = resource == null ? null : Native.class.getResourceAsStream(resource)) {
            if (stream == null) {
                if (Native.class.getResource("/native/") == null && platform != null) return null;
                throw new UnsatisfiedLinkError("This jar holds no RiceMath library for platform " + shown
                    + ". Set -Dricemath.ode.lib=/path/to/the/library or RICEMATH_ODE_LIB");
            }
            Path dir = Files.createTempDirectory("ricemath-ode-");
            Path path = dir.resolve(fileName(platform));
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                try { Files.deleteIfExists(path); Files.deleteIfExists(dir); } catch (IOException ignored) { /* best effort */ }
            }));
            Files.copy(stream, path);
            return SymbolLookup.libraryLookup(path, Arena.global());
        } catch (IOException | IllegalArgumentException e) {
            throw new UnsatisfiedLinkError("Cannot load the RiceMath library for platform " + shown
                + " from the jar (" + e + "). Set -Dricemath.ode.lib=/path/to/the/library");
        }
    }
    private static final class Library { static final SymbolLookup SYMBOLS = load(); }
    // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
    @SuppressWarnings("restricted")
    static Object invoke(String symbol, MemoryLayout result, MemoryLayout[] parameters, Object... args) {
        var address = Library.SYMBOLS.find(symbol).orElseThrow(() -> new UnsatisfiedLinkError(symbol));
        var handle = LINKER.downcallHandle(address, FunctionDescriptor.of(result, parameters));
        try { return handle.invokeWithArguments(args); }
        catch (RuntimeException | Error e) { throw e; }
        catch (Throwable e) { throw new IllegalStateException("Native call " + symbol, e); }
    }
    static final MemoryLayout S_rm_ode_options = struct(D, D, D, D, I);
    static final long O_rm_ode_options_rtol = offset(S_rm_ode_options, 0);
    static final long O_rm_ode_options_atol = offset(S_rm_ode_options, 1);
    static final long O_rm_ode_options_first_step = offset(S_rm_ode_options, 2);
    static final long O_rm_ode_options_max_step = offset(S_rm_ode_options, 3);
    static final long O_rm_ode_options_max_steps = offset(S_rm_ode_options, 4);
    static Ode.Options readOptions(MemorySegment s) {
        return new Ode.Options(s.get(D, O_rm_ode_options_rtol), s.get(D, O_rm_ode_options_atol), s.get(D, O_rm_ode_options_first_step), s.get(D, O_rm_ode_options_max_step), s.get(I, O_rm_ode_options_max_steps));
    }
    static MemorySegment pack(Call c, Ode.Options v) {
        Objects.requireNonNull(v);
        MemorySegment s = c.arena.allocate(S_rm_ode_options);
        s.set(D, O_rm_ode_options_rtol, v.rtol());
        s.set(D, O_rm_ode_options_atol, v.atol());
        s.set(D, O_rm_ode_options_first_step, v.firstStep());
        s.set(D, O_rm_ode_options_max_step, v.maxStep());
        s.set(I, O_rm_ode_options_max_steps, v.maxSteps());
        return s;
    }
    static final MemoryLayout S_rm_ode_options_f32 = struct(F, F, F, F, I);
    static final long O_rm_ode_options_f32_rtol = offset(S_rm_ode_options_f32, 0);
    static final long O_rm_ode_options_f32_atol = offset(S_rm_ode_options_f32, 1);
    static final long O_rm_ode_options_f32_first_step = offset(S_rm_ode_options_f32, 2);
    static final long O_rm_ode_options_f32_max_step = offset(S_rm_ode_options_f32, 3);
    static final long O_rm_ode_options_f32_max_steps = offset(S_rm_ode_options_f32, 4);
    static Ode.OptionsFloat readOptionsFloat(MemorySegment s) {
        return new Ode.OptionsFloat(s.get(F, O_rm_ode_options_f32_rtol), s.get(F, O_rm_ode_options_f32_atol), s.get(F, O_rm_ode_options_f32_first_step), s.get(F, O_rm_ode_options_f32_max_step), s.get(I, O_rm_ode_options_f32_max_steps));
    }
    static MemorySegment pack(Call c, Ode.OptionsFloat v) {
        Objects.requireNonNull(v);
        MemorySegment s = c.arena.allocate(S_rm_ode_options_f32);
        s.set(F, O_rm_ode_options_f32_rtol, v.rtol());
        s.set(F, O_rm_ode_options_f32_atol, v.atol());
        s.set(F, O_rm_ode_options_f32_first_step, v.firstStep());
        s.set(F, O_rm_ode_options_f32_max_step, v.maxStep());
        s.set(I, O_rm_ode_options_f32_max_steps, v.maxSteps());
        return s;
    }
    static final MemoryLayout S_rm_ode_stats = struct(I, I, I, I, I);
    static final long O_rm_ode_stats_steps = offset(S_rm_ode_stats, 0);
    static final long O_rm_ode_stats_accepted = offset(S_rm_ode_stats, 1);
    static final long O_rm_ode_stats_rejected = offset(S_rm_ode_stats, 2);
    static final long O_rm_ode_stats_evaluations = offset(S_rm_ode_stats, 3);
    static final long O_rm_ode_stats_jacobians = offset(S_rm_ode_stats, 4);
    static Ode.Stats readStats(MemorySegment s) {
        return new Ode.Stats(s.get(I, O_rm_ode_stats_steps), s.get(I, O_rm_ode_stats_accepted), s.get(I, O_rm_ode_stats_rejected), s.get(I, O_rm_ode_stats_evaluations), s.get(I, O_rm_ode_stats_jacobians));
    }
    static MemorySegment pack(Call c, Ode.Stats v) {
        Objects.requireNonNull(v);
        MemorySegment s = c.arena.allocate(S_rm_ode_stats);
        s.set(I, O_rm_ode_stats_steps, v.steps());
        s.set(I, O_rm_ode_stats_accepted, v.accepted());
        s.set(I, O_rm_ode_stats_rejected, v.rejected());
        s.set(I, O_rm_ode_stats_evaluations, v.evaluations());
        s.set(I, O_rm_ode_stats_jacobians, v.jacobians());
        return s;
    }
    static final MemoryLayout S_rm_ode_event = struct(D, I, S_rm_ode_stats);
    static final long O_rm_ode_event_t = offset(S_rm_ode_event, 0);
    static final long O_rm_ode_event_found = offset(S_rm_ode_event, 1);
    static final long O_rm_ode_event_stats = offset(S_rm_ode_event, 2);
    static Ode.Event readEvent(MemorySegment s) {
        return new Ode.Event(s.get(D, O_rm_ode_event_t), s.get(I, O_rm_ode_event_found), readStats(s.asSlice(O_rm_ode_event_stats)));
    }
    static MemorySegment pack(Call c, Ode.Event v) {
        Objects.requireNonNull(v);
        MemorySegment s = c.arena.allocate(S_rm_ode_event);
        s.set(D, O_rm_ode_event_t, v.t());
        s.set(I, O_rm_ode_event_found, v.found());
        MemorySegment.copy(pack(c, v.stats()), 0, s, O_rm_ode_event_stats, S_rm_ode_stats.byteSize());
        return s;
    }
    static final MemoryLayout S_rm_ode_event_f32 = struct(F, I, S_rm_ode_stats);
    static final long O_rm_ode_event_f32_t = offset(S_rm_ode_event_f32, 0);
    static final long O_rm_ode_event_f32_found = offset(S_rm_ode_event_f32, 1);
    static final long O_rm_ode_event_f32_stats = offset(S_rm_ode_event_f32, 2);
    static Ode.EventFloat readEventFloat(MemorySegment s) {
        return new Ode.EventFloat(s.get(F, O_rm_ode_event_f32_t), s.get(I, O_rm_ode_event_f32_found), readStats(s.asSlice(O_rm_ode_event_f32_stats)));
    }
    static MemorySegment pack(Call c, Ode.EventFloat v) {
        Objects.requireNonNull(v);
        MemorySegment s = c.arena.allocate(S_rm_ode_event_f32);
        s.set(F, O_rm_ode_event_f32_t, v.t());
        s.set(I, O_rm_ode_event_f32_found, v.found());
        MemorySegment.copy(pack(c, v.stats()), 0, s, O_rm_ode_event_f32_stats, S_rm_ode_stats.byteSize());
        return s;
    }
    static final MemoryLayout S_rm_ode_accepted = struct(D, D, P, P, P, P, Z);
    static final long O_rm_ode_accepted_t0 = offset(S_rm_ode_accepted, 0);
    static final long O_rm_ode_accepted_t1 = offset(S_rm_ode_accepted, 1);
    static final long O_rm_ode_accepted_y0 = offset(S_rm_ode_accepted, 2);
    static final long O_rm_ode_accepted_y1 = offset(S_rm_ode_accepted, 3);
    static final long O_rm_ode_accepted_f0 = offset(S_rm_ode_accepted, 4);
    static final long O_rm_ode_accepted_f1 = offset(S_rm_ode_accepted, 5);
    static final long O_rm_ode_accepted_n = offset(S_rm_ode_accepted, 6);
    static Ode.Accepted readAccepted(MemorySegment s) {
        return new Ode.Accepted(s.get(D, O_rm_ode_accepted_t0), s.get(D, O_rm_ode_accepted_t1), arrayDouble(s.get(P, O_rm_ode_accepted_y0), size(s, O_rm_ode_accepted_n)), arrayDouble(s.get(P, O_rm_ode_accepted_y1), size(s, O_rm_ode_accepted_n)), arrayDouble(s.get(P, O_rm_ode_accepted_f0), size(s, O_rm_ode_accepted_n)), arrayDouble(s.get(P, O_rm_ode_accepted_f1), size(s, O_rm_ode_accepted_n)), size(s, O_rm_ode_accepted_n));
    }
    static MemorySegment pack(Call c, Ode.Accepted v) {
        Objects.requireNonNull(v);
        MemorySegment s = c.arena.allocate(S_rm_ode_accepted);
        s.set(D, O_rm_ode_accepted_t0, v.t0());
        s.set(D, O_rm_ode_accepted_t1, v.t1());
        requireLength(v.y0().length, v.n());
        s.set(P, O_rm_ode_accepted_y0, c.buffer(v.y0()));
        requireLength(v.y1().length, v.n());
        s.set(P, O_rm_ode_accepted_y1, c.buffer(v.y1()));
        requireLength(v.f0().length, v.n());
        s.set(P, O_rm_ode_accepted_f0, c.buffer(v.f0()));
        requireLength(v.f1().length, v.n());
        s.set(P, O_rm_ode_accepted_f1, c.buffer(v.f1()));
        putSize(s, O_rm_ode_accepted_n, v.n());
        return s;
    }
    static final MemoryLayout S_rm_ode_accepted_f32 = struct(F, F, P, P, P, P, Z);
    static final long O_rm_ode_accepted_f32_t0 = offset(S_rm_ode_accepted_f32, 0);
    static final long O_rm_ode_accepted_f32_t1 = offset(S_rm_ode_accepted_f32, 1);
    static final long O_rm_ode_accepted_f32_y0 = offset(S_rm_ode_accepted_f32, 2);
    static final long O_rm_ode_accepted_f32_y1 = offset(S_rm_ode_accepted_f32, 3);
    static final long O_rm_ode_accepted_f32_f0 = offset(S_rm_ode_accepted_f32, 4);
    static final long O_rm_ode_accepted_f32_f1 = offset(S_rm_ode_accepted_f32, 5);
    static final long O_rm_ode_accepted_f32_n = offset(S_rm_ode_accepted_f32, 6);
    static Ode.AcceptedFloat readAcceptedFloat(MemorySegment s) {
        return new Ode.AcceptedFloat(s.get(F, O_rm_ode_accepted_f32_t0), s.get(F, O_rm_ode_accepted_f32_t1), arrayFloat(s.get(P, O_rm_ode_accepted_f32_y0), size(s, O_rm_ode_accepted_f32_n)), arrayFloat(s.get(P, O_rm_ode_accepted_f32_y1), size(s, O_rm_ode_accepted_f32_n)), arrayFloat(s.get(P, O_rm_ode_accepted_f32_f0), size(s, O_rm_ode_accepted_f32_n)), arrayFloat(s.get(P, O_rm_ode_accepted_f32_f1), size(s, O_rm_ode_accepted_f32_n)), size(s, O_rm_ode_accepted_f32_n));
    }
    static MemorySegment pack(Call c, Ode.AcceptedFloat v) {
        Objects.requireNonNull(v);
        MemorySegment s = c.arena.allocate(S_rm_ode_accepted_f32);
        s.set(F, O_rm_ode_accepted_f32_t0, v.t0());
        s.set(F, O_rm_ode_accepted_f32_t1, v.t1());
        requireLength(v.y0().length, v.n());
        s.set(P, O_rm_ode_accepted_f32_y0, c.buffer(v.y0()));
        requireLength(v.y1().length, v.n());
        s.set(P, O_rm_ode_accepted_f32_y1, c.buffer(v.y1()));
        requireLength(v.f0().length, v.n());
        s.set(P, O_rm_ode_accepted_f32_f0, c.buffer(v.f0()));
        requireLength(v.f1().length, v.n());
        s.set(P, O_rm_ode_accepted_f32_f1, c.buffer(v.f1()));
        putSize(s, O_rm_ode_accepted_f32_n, v.n());
        return s;
    }
    static final MemoryLayout S_rm_ode_error_detail = struct(I, I, L, L, L, D, D, MemoryLayout.sequenceLayout(32, B), MemoryLayout.sequenceLayout(128, B));
    static final long O_rm_ode_error_detail_code = offset(S_rm_ode_error_detail, 0);
    static final long O_rm_ode_error_detail_set = offset(S_rm_ode_error_detail, 1);
    static final long O_rm_ode_error_detail_expected = offset(S_rm_ode_error_detail, 2);
    static final long O_rm_ode_error_detail_found = offset(S_rm_ode_error_detail, 3);
    static final long O_rm_ode_error_detail_index = offset(S_rm_ode_error_detail, 4);
    static final long O_rm_ode_error_detail_expected_value = offset(S_rm_ode_error_detail, 5);
    static final long O_rm_ode_error_detail_found_value = offset(S_rm_ode_error_detail, 6);
    static final long O_rm_ode_error_detail_field = offset(S_rm_ode_error_detail, 7);
    static final long O_rm_ode_error_detail_reason = offset(S_rm_ode_error_detail, 8);
    static Ode.ErrorDetail readErrorDetail(MemorySegment s) {
        return new Ode.ErrorDetail(s.get(I, O_rm_ode_error_detail_code), s.get(I, O_rm_ode_error_detail_set), s.get(L, O_rm_ode_error_detail_expected), s.get(L, O_rm_ode_error_detail_found), s.get(L, O_rm_ode_error_detail_index), s.get(D, O_rm_ode_error_detail_expected_value), s.get(D, O_rm_ode_error_detail_found_value), s.asSlice(O_rm_ode_error_detail_field, 32).getString(0), s.asSlice(O_rm_ode_error_detail_reason, 128).getString(0));
    }
    static void requireLength(int length, long needed) {
        if (needed < 0 || needed > length) throw new IllegalArgumentException("Array length " + length + " is less than " + needed);
    }
    static void rethrow(Throwable e) {
        if (e instanceof RuntimeException r) throw r;
        if (e instanceof Error r) throw r;
        throw new IllegalStateException("Callback failed", e);
    }
    static final class Call implements AutoCloseable {
        final Arena arena = Arena.ofConfined();
        final List<Runnable> copies = new ArrayList<>();
        Throwable failure;
        MemorySegment allocate(MemoryLayout layout) { return arena.allocate(layout); }
        Object invoke(String symbol, MemoryLayout result, MemoryLayout[] parameters, Object... args) {
            if (!arena.scope().isAlive()) throw new IllegalStateException("Call arena is closed");
            return Native.invoke(symbol, result, parameters, args);
        }
        void check(int status, MemorySegment detail) {
            if (failure != null) rethrow(failure);
            if (status != 0) throw new OdeException(readErrorDetail(detail));
            copies.forEach(Runnable::run);
        }
        @Override public void close() { arena.close(); }
        MemorySegment buffer(double[] a) {
            Objects.requireNonNull(a);
            var s = arena.allocate(Math.max(1L, a.length) * D.byteSize(), D.byteAlignment());
            MemorySegment.copy(MemorySegment.ofArray(a), 0, s, 0, (long)a.length * D.byteSize());
            copies.add(() -> MemorySegment.copy(s, 0, MemorySegment.ofArray(a), 0, (long)a.length * D.byteSize()));
            return s;
        }
        MemorySegment buffer(float[] a) {
            Objects.requireNonNull(a);
            var s = arena.allocate(Math.max(1L, a.length) * F.byteSize(), F.byteAlignment());
            MemorySegment.copy(MemorySegment.ofArray(a), 0, s, 0, (long)a.length * F.byteSize());
            copies.add(() -> MemorySegment.copy(s, 0, MemorySegment.ofArray(a), 0, (long)a.length * F.byteSize()));
            return s;
        }
        MemorySegment buffer(boolean[] a) {
            Objects.requireNonNull(a);
            var s = arena.allocate(Math.max(1L, a.length));
            for (int i=0; i<a.length; i++) s.set(java.lang.foreign.ValueLayout.JAVA_BYTE, i, (byte)(a[i] ? 1 : 0));
            return s;
        }
        MemorySegment buffer(long[] a) {
            Objects.requireNonNull(a);
            var s = arena.allocate(Math.max(1L, a.length) * Z.byteSize(), Z.byteAlignment());
            for (int i=0; i<a.length; i++) putSize(s, i * Z.byteSize(), a[i]);
            copies.add(() -> { for (int i=0; i<a.length; i++) a[i] = size(s, i * Z.byteSize()); });
            return s;
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        MemorySegment callbackRhs(Ode.Rhs callback) {
            Objects.requireNonNull(callback);
            try {
                var type = MethodType.methodType(void.class, Ode.Rhs.class, double.class, MemorySegment.class, MemorySegment.class, long.class, MemorySegment.class);
                var handle = MethodHandles.lookup().findVirtual(Call.class, "callRhs", type).bindTo(this).bindTo(callback);
                var descriptor = FunctionDescriptor.ofVoid(D, P, P, Z, P);
                handle = handle.asType(descriptor.toMethodType());
                return LINKER.upcallStub(handle, descriptor, arena);
            } catch (ReflectiveOperationException e) { throw new IllegalStateException(e); }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        void callRhs(Ode.Rhs callback, double t, MemorySegment y, MemorySegment dy, long n, MemorySegment ctx) {
            try {
                if (failure != null) throw failure;
                var input = arrayDouble(y, n);
                var output = new double[Math.toIntExact(n)];
                callback.apply(t, input, output);
                write(dy, output);
            } catch (Throwable e) {
                if (failure == null) failure = e;
                dy.reinterpret(n * 8L).fill((byte)0xff);
            }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        MemorySegment callbackRhsFloat(Ode.RhsFloat callback) {
            Objects.requireNonNull(callback);
            try {
                var type = MethodType.methodType(void.class, Ode.RhsFloat.class, float.class, MemorySegment.class, MemorySegment.class, long.class, MemorySegment.class);
                var handle = MethodHandles.lookup().findVirtual(Call.class, "callRhsFloat", type).bindTo(this).bindTo(callback);
                var descriptor = FunctionDescriptor.ofVoid(F, P, P, Z, P);
                handle = handle.asType(descriptor.toMethodType());
                return LINKER.upcallStub(handle, descriptor, arena);
            } catch (ReflectiveOperationException e) { throw new IllegalStateException(e); }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        void callRhsFloat(Ode.RhsFloat callback, float t, MemorySegment y, MemorySegment dy, long n, MemorySegment ctx) {
            try {
                if (failure != null) throw failure;
                var input = arrayFloat(y, n);
                var output = new float[Math.toIntExact(n)];
                callback.apply(t, input, output);
                write(dy, output);
            } catch (Throwable e) {
                if (failure == null) failure = e;
                dy.reinterpret(n * 4L).fill((byte)0xff);
            }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        MemorySegment callbackJac(Ode.Jac callback) {
            Objects.requireNonNull(callback);
            try {
                var type = MethodType.methodType(void.class, Ode.Jac.class, double.class, MemorySegment.class, MemorySegment.class, MemorySegment.class, long.class, MemorySegment.class);
                var handle = MethodHandles.lookup().findVirtual(Call.class, "callJac", type).bindTo(this).bindTo(callback);
                var descriptor = FunctionDescriptor.ofVoid(D, P, P, P, Z, P);
                handle = handle.asType(descriptor.toMethodType());
                return LINKER.upcallStub(handle, descriptor, arena);
            } catch (ReflectiveOperationException e) { throw new IllegalStateException(e); }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        void callJac(Ode.Jac callback, double t, MemorySegment y, MemorySegment dfdy, MemorySegment dfdt, long n, MemorySegment ctx) {
            try {
                if (failure != null) throw failure;
                var input = arrayDouble(y, n);
                var matrix = new double[Math.toIntExact(Math.multiplyExact(n, n))];
                var time = new double[Math.toIntExact(n)];
                callback.apply(t, input, matrix, time);
                write(dfdy, matrix); write(dfdt, time);
            } catch (Throwable e) {
                if (failure == null) failure = e;
                dfdy.reinterpret(n * n * 8L).fill((byte)0xff);
                dfdt.reinterpret(n * 8L).fill((byte)0xff);
            }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        MemorySegment callbackJacFloat(Ode.JacFloat callback) {
            Objects.requireNonNull(callback);
            try {
                var type = MethodType.methodType(void.class, Ode.JacFloat.class, float.class, MemorySegment.class, MemorySegment.class, MemorySegment.class, long.class, MemorySegment.class);
                var handle = MethodHandles.lookup().findVirtual(Call.class, "callJacFloat", type).bindTo(this).bindTo(callback);
                var descriptor = FunctionDescriptor.ofVoid(F, P, P, P, Z, P);
                handle = handle.asType(descriptor.toMethodType());
                return LINKER.upcallStub(handle, descriptor, arena);
            } catch (ReflectiveOperationException e) { throw new IllegalStateException(e); }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        void callJacFloat(Ode.JacFloat callback, float t, MemorySegment y, MemorySegment dfdy, MemorySegment dfdt, long n, MemorySegment ctx) {
            try {
                if (failure != null) throw failure;
                var input = arrayFloat(y, n);
                var matrix = new float[Math.toIntExact(Math.multiplyExact(n, n))];
                var time = new float[Math.toIntExact(n)];
                callback.apply(t, input, matrix, time);
                write(dfdy, matrix); write(dfdt, time);
            } catch (Throwable e) {
                if (failure == null) failure = e;
                dfdy.reinterpret(n * n * 4L).fill((byte)0xff);
                dfdt.reinterpret(n * 4L).fill((byte)0xff);
            }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        MemorySegment callbackJacobian(Ode.Jacobian callback) {
            Objects.requireNonNull(callback);
            try {
                var type = MethodType.methodType(void.class, Ode.Jacobian.class, double.class, MemorySegment.class, MemorySegment.class, long.class, MemorySegment.class);
                var handle = MethodHandles.lookup().findVirtual(Call.class, "callJacobian", type).bindTo(this).bindTo(callback);
                var descriptor = FunctionDescriptor.ofVoid(D, P, P, Z, P);
                handle = handle.asType(descriptor.toMethodType());
                return LINKER.upcallStub(handle, descriptor, arena);
            } catch (ReflectiveOperationException e) { throw new IllegalStateException(e); }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        void callJacobian(Ode.Jacobian callback, double t, MemorySegment y, MemorySegment dfdy, long n, MemorySegment ctx) {
            try {
                if (failure != null) throw failure;
                var input = arrayDouble(y, n);
                var matrix = new double[Math.toIntExact(Math.multiplyExact(n, n))];
                callback.apply(t, input, matrix);
                write(dfdy, matrix);
            } catch (Throwable e) {
                if (failure == null) failure = e;
                dfdy.reinterpret(n * n * 8L).fill((byte)0xff);
            }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        MemorySegment callbackJacobianFloat(Ode.JacobianFloat callback) {
            Objects.requireNonNull(callback);
            try {
                var type = MethodType.methodType(void.class, Ode.JacobianFloat.class, float.class, MemorySegment.class, MemorySegment.class, long.class, MemorySegment.class);
                var handle = MethodHandles.lookup().findVirtual(Call.class, "callJacobianFloat", type).bindTo(this).bindTo(callback);
                var descriptor = FunctionDescriptor.ofVoid(F, P, P, Z, P);
                handle = handle.asType(descriptor.toMethodType());
                return LINKER.upcallStub(handle, descriptor, arena);
            } catch (ReflectiveOperationException e) { throw new IllegalStateException(e); }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        void callJacobianFloat(Ode.JacobianFloat callback, float t, MemorySegment y, MemorySegment dfdy, long n, MemorySegment ctx) {
            try {
                if (failure != null) throw failure;
                var input = arrayFloat(y, n);
                var matrix = new float[Math.toIntExact(Math.multiplyExact(n, n))];
                callback.apply(t, input, matrix);
                write(dfdy, matrix);
            } catch (Throwable e) {
                if (failure == null) failure = e;
                dfdy.reinterpret(n * n * 4L).fill((byte)0xff);
            }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        MemorySegment callbackResidual(Ode.Residual callback) {
            Objects.requireNonNull(callback);
            try {
                var type = MethodType.methodType(void.class, Ode.Residual.class, double.class, MemorySegment.class, MemorySegment.class, MemorySegment.class, long.class, MemorySegment.class);
                var handle = MethodHandles.lookup().findVirtual(Call.class, "callResidual", type).bindTo(this).bindTo(callback);
                var descriptor = FunctionDescriptor.ofVoid(D, P, P, P, Z, P);
                handle = handle.asType(descriptor.toMethodType());
                return LINKER.upcallStub(handle, descriptor, arena);
            } catch (ReflectiveOperationException e) { throw new IllegalStateException(e); }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        void callResidual(Ode.Residual callback, double t, MemorySegment y, MemorySegment yp, MemorySegment out, long n, MemorySegment ctx) {
            try {
                if (failure != null) throw failure;
                var input = arrayDouble(y, n);
                var slope = arrayDouble(yp, n);
                var output = new double[Math.toIntExact(n)];
                callback.apply(t, input, slope, output);
                write(out, output);
            } catch (Throwable e) {
                if (failure == null) failure = e;
                out.reinterpret(n * 8L).fill((byte)0xff);
            }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        MemorySegment callbackDaeJacobian(Ode.DaeJacobian callback) {
            return callbackDaeJacobian(callback, -1);
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        MemorySegment callbackDaeJacobian(Ode.DaeJacobian callback, long length) {
            Objects.requireNonNull(callback);
            try {
                var type = MethodType.methodType(void.class, Ode.DaeJacobian.class, long.class, double.class, MemorySegment.class, MemorySegment.class, double.class, MemorySegment.class, long.class, MemorySegment.class);
                var handle = MethodHandles.insertArguments(MethodHandles.lookup().findVirtual(Call.class, "callDaeJacobian", type), 0, this, callback, length);
                var descriptor = FunctionDescriptor.ofVoid(D, P, P, D, P, Z, P);
                handle = handle.asType(descriptor.toMethodType());
                return LINKER.upcallStub(handle, descriptor, arena);
            } catch (ReflectiveOperationException e) { throw new IllegalStateException(e); }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        void callDaeJacobian(Ode.DaeJacobian callback, long length, double t, MemorySegment y, MemorySegment yp, double c, MemorySegment out, long n, MemorySegment ctx) {
            try {
                if (failure != null) throw failure;
                var input = arrayDouble(y, n);
                var slope = arrayDouble(yp, n);
                var matrix = new double[Math.toIntExact(length < 0 ? Math.multiplyExact(n, n) : length)];
                callback.apply(t, input, slope, c, matrix);
                write(out, matrix);
            } catch (Throwable e) {
                if (failure == null) failure = e;
                out.reinterpret((length < 0 ? n * n : length) * 8L).fill((byte)0xff);
            }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        MemorySegment callbackResidualFloat(Ode.ResidualFloat callback) {
            Objects.requireNonNull(callback);
            try {
                var type = MethodType.methodType(void.class, Ode.ResidualFloat.class, float.class, MemorySegment.class, MemorySegment.class, MemorySegment.class, long.class, MemorySegment.class);
                var handle = MethodHandles.lookup().findVirtual(Call.class, "callResidualFloat", type).bindTo(this).bindTo(callback);
                var descriptor = FunctionDescriptor.ofVoid(F, P, P, P, Z, P);
                handle = handle.asType(descriptor.toMethodType());
                return LINKER.upcallStub(handle, descriptor, arena);
            } catch (ReflectiveOperationException e) { throw new IllegalStateException(e); }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        void callResidualFloat(Ode.ResidualFloat callback, float t, MemorySegment y, MemorySegment yp, MemorySegment out, long n, MemorySegment ctx) {
            try {
                if (failure != null) throw failure;
                var input = arrayFloat(y, n);
                var slope = arrayFloat(yp, n);
                var output = new float[Math.toIntExact(n)];
                callback.apply(t, input, slope, output);
                write(out, output);
            } catch (Throwable e) {
                if (failure == null) failure = e;
                out.reinterpret(n * 4L).fill((byte)0xff);
            }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        MemorySegment callbackDaeJacobianFloat(Ode.DaeJacobianFloat callback) {
            return callbackDaeJacobianFloat(callback, -1);
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        MemorySegment callbackDaeJacobianFloat(Ode.DaeJacobianFloat callback, long length) {
            Objects.requireNonNull(callback);
            try {
                var type = MethodType.methodType(void.class, Ode.DaeJacobianFloat.class, long.class, float.class, MemorySegment.class, MemorySegment.class, float.class, MemorySegment.class, long.class, MemorySegment.class);
                var handle = MethodHandles.insertArguments(MethodHandles.lookup().findVirtual(Call.class, "callDaeJacobianFloat", type), 0, this, callback, length);
                var descriptor = FunctionDescriptor.ofVoid(F, P, P, F, P, Z, P);
                handle = handle.asType(descriptor.toMethodType());
                return LINKER.upcallStub(handle, descriptor, arena);
            } catch (ReflectiveOperationException e) { throw new IllegalStateException(e); }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        void callDaeJacobianFloat(Ode.DaeJacobianFloat callback, long length, float t, MemorySegment y, MemorySegment yp, float c, MemorySegment out, long n, MemorySegment ctx) {
            try {
                if (failure != null) throw failure;
                var input = arrayFloat(y, n);
                var slope = arrayFloat(yp, n);
                var matrix = new float[Math.toIntExact(length < 0 ? Math.multiplyExact(n, n) : length)];
                callback.apply(t, input, slope, c, matrix);
                write(out, matrix);
            } catch (Throwable e) {
                if (failure == null) failure = e;
                out.reinterpret((length < 0 ? n * n : length) * 4L).fill((byte)0xff);
            }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        MemorySegment callbackEventFn(Ode.EventFn callback) {
            Objects.requireNonNull(callback);
            try {
                var type = MethodType.methodType(double.class, Ode.EventFn.class, double.class, MemorySegment.class, long.class, MemorySegment.class);
                var handle = MethodHandles.lookup().findVirtual(Call.class, "callEventFn", type).bindTo(this).bindTo(callback);
                var descriptor = FunctionDescriptor.of(D, D, P, Z, P);
                handle = handle.asType(descriptor.toMethodType());
                return LINKER.upcallStub(handle, descriptor, arena);
            } catch (ReflectiveOperationException e) { throw new IllegalStateException(e); }
        }
        double callEventFn(Ode.EventFn callback, double t, MemorySegment y, long n, MemorySegment ctx) {
            try {
                if (failure != null) throw failure;
                var input = arrayDouble(y, n);
                return callback.apply(t, input);
            } catch (Throwable e) {
                if (failure == null) failure = e;
                return Double.NaN;
            }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        MemorySegment callbackEventFnFloat(Ode.EventFnFloat callback) {
            Objects.requireNonNull(callback);
            try {
                var type = MethodType.methodType(float.class, Ode.EventFnFloat.class, float.class, MemorySegment.class, long.class, MemorySegment.class);
                var handle = MethodHandles.lookup().findVirtual(Call.class, "callEventFnFloat", type).bindTo(this).bindTo(callback);
                var descriptor = FunctionDescriptor.of(F, F, P, Z, P);
                handle = handle.asType(descriptor.toMethodType());
                return LINKER.upcallStub(handle, descriptor, arena);
            } catch (ReflectiveOperationException e) { throw new IllegalStateException(e); }
        }
        float callEventFnFloat(Ode.EventFnFloat callback, float t, MemorySegment y, long n, MemorySegment ctx) {
            try {
                if (failure != null) throw failure;
                var input = arrayFloat(y, n);
                return callback.apply(t, input);
            } catch (Throwable e) {
                if (failure == null) failure = e;
                return Float.NaN;
            }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        MemorySegment callbackObserver(Ode.Observer callback) {
            Objects.requireNonNull(callback);
            try {
                var type = MethodType.methodType(int.class, Ode.Observer.class, MemorySegment.class, MemorySegment.class);
                var handle = MethodHandles.lookup().findVirtual(Call.class, "callObserver", type).bindTo(this).bindTo(callback);
                var descriptor = FunctionDescriptor.of(I, P, P);
                handle = handle.asType(descriptor.toMethodType());
                return LINKER.upcallStub(handle, descriptor, arena);
            } catch (ReflectiveOperationException e) { throw new IllegalStateException(e); }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        int callObserver(Ode.Observer callback, MemorySegment step, MemorySegment ctx) {
            try {
                if (failure != null) throw failure;
                return callback.apply(readAccepted(step.reinterpret(S_rm_ode_accepted.byteSize()))) ? 1 : 0;
            } catch (Throwable e) {
                if (failure == null) failure = e;
                return 1;
            }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        MemorySegment callbackObserverFloat(Ode.ObserverFloat callback) {
            Objects.requireNonNull(callback);
            try {
                var type = MethodType.methodType(int.class, Ode.ObserverFloat.class, MemorySegment.class, MemorySegment.class);
                var handle = MethodHandles.lookup().findVirtual(Call.class, "callObserverFloat", type).bindTo(this).bindTo(callback);
                var descriptor = FunctionDescriptor.of(I, P, P);
                handle = handle.asType(descriptor.toMethodType());
                return LINKER.upcallStub(handle, descriptor, arena);
            } catch (ReflectiveOperationException e) { throw new IllegalStateException(e); }
        }
        // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
        @SuppressWarnings("restricted")
        int callObserverFloat(Ode.ObserverFloat callback, MemorySegment step, MemorySegment ctx) {
            try {
                if (failure != null) throw failure;
                return callback.apply(readAcceptedFloat(step.reinterpret(S_rm_ode_accepted_f32.byteSize()))) ? 1 : 0;
            } catch (Throwable e) {
                if (failure == null) failure = e;
                return 1;
            }
        }
    }
    // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
    @SuppressWarnings("restricted")
    static double[] arrayDouble(MemorySegment s, long n) {
        return s.reinterpret(Math.multiplyExact(n, D.byteSize())).toArray(D);
    }
    // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
    @SuppressWarnings("restricted")
    static void write(MemorySegment s, double[] values) {
        long bytes = (long)values.length * D.byteSize();
        MemorySegment.copy(MemorySegment.ofArray(values), 0, s.reinterpret(bytes), 0, bytes);
    }
    // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
    @SuppressWarnings("restricted")
    static float[] arrayFloat(MemorySegment s, long n) {
        return s.reinterpret(Math.multiplyExact(n, F.byteSize())).toArray(F);
    }
    // FFM boundary: descriptors, lengths, and arena lifetime are checked here.
    @SuppressWarnings("restricted")
    static void write(MemorySegment s, float[] values) {
        long bytes = (long)values.length * F.byteSize();
        MemorySegment.copy(MemorySegment.ofArray(values), 0, s.reinterpret(bytes), 0, bytes);
    }
}
