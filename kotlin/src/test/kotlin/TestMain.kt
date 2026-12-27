package com.ricemath.ode.kotlin

import java.lang.reflect.Array as JArray
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.sqrt

private val NAMES = listOf(
    "errorNorm", "initialStep", "hermite", "step", "workLen", "solve", "solveWith",
    "solveDense", "solveIntegral", "solveEvent", "solveEventDir", "solveFixed",
    "richardsonWorkLen", "solveFixedRichardson", "luFactor", "luSolve", "bandLen",
    "bandLuFactor", "bandLuSolve", "luDet", "luSolveTranspose", "bandLuDet",
    "matrixNorm1", "luRcond1", "rosenbrock23WorkLen", "fdJacobian", "rosenbrock23Step",
    "rosenbrock23", "rosenbrock23FdWorkLen", "rosenbrock23Fd",
)
private val TRIG = HashMap<Long, DoubleArray>()
private val ROOT: Path = Path.of(".").toAbsolutePath().normalize()
private const val KIND_INVALID = "INVALID_INPUT"

private fun check(ok: Boolean, message: () -> String) {
    if (!ok) throw AssertionError(message())
}

private fun trig(t: Double): DoubleArray =
    TRIG[t.toRawBits()] ?: throw AssertionError("Missing native trig value: $t")

private fun decode(s: String): DoubleArray =
    if (s == "-") DoubleArray(0)
    else s.split(",").map { java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(it, 16)) }.toDoubleArray()

private fun rhs(p: Int): Rhs = Rhs { t, y, d ->
    when (p) {
        0 -> d[0] = -y[0]
        1 -> { d[0] = y[1]; d[1] = -y[0] }
        2 -> d[0] = y[0] * (1 - y[0])
        3 -> d[0] = -(2 * t) * y[0]
        4 -> {
            val r2 = y[0] * y[0] + y[1] * y[1]
            val r3 = r2 * sqrt(r2)
            d[0] = y[2]; d[1] = y[3]; d[2] = -y[0] / r3; d[3] = -y[1] / r3
        }
        5 -> { d[0] = -501 * y[0] + 500 * y[1]; d[1] = 500 * y[0] - 501 * y[1] }
        6 -> { val g = trig(t); d[0] = -10000 * (y[0] - g[0]) + g[1] }
        else -> throw AssertionError(p)
    }
}

private fun rhsFloat(p: Int): RhsFloat = RhsFloat { t, y, d ->
    when (p) {
        0 -> d[0] = -y[0]
        1 -> { d[0] = y[1]; d[1] = -y[0] }
        2 -> d[0] = y[0] * (1 - y[0])
        3 -> d[0] = -(2 * t) * y[0]
        4 -> {
            val r2 = y[0] * y[0] + y[1] * y[1]
            val r3 = r2 * sqrt(r2.toDouble()).toFloat()
            d[0] = y[2]; d[1] = y[3]; d[2] = -y[0] / r3; d[3] = -y[1] / r3
        }
        5 -> { d[0] = -501 * y[0] + 500 * y[1]; d[1] = 500 * y[0] - 501 * y[1] }
        6 -> { val g = trig(t.toDouble()); d[0] = -10000 * (y[0] - g[0].toFloat()) + g[1].toFloat() }
        else -> throw AssertionError(p)
    }
}

private fun jac(p: Int): Jac = Jac { t, y, j, dt ->
    when (p) {
        0 -> j[0] = -1.0
        1 -> { j[1] = 1.0; j[2] = -1.0 }
        2 -> j[0] = 1 - 2 * y[0]
        3 -> { j[0] = -2 * t; dt[0] = -2 * y[0] }
        5 -> { j[0] = -501.0; j[1] = 500.0; j[2] = 500.0; j[3] = -501.0 }
        6 -> { val g = trig(t); j[0] = -10000.0; dt[0] = 10000 * g[1] - g[0] }
        else -> throw AssertionError(p)
    }
}

private fun jacFloat(p: Int): JacFloat = JacFloat { t, y, j, dt ->
    when (p) {
        0 -> j[0] = -1f
        1 -> { j[1] = 1f; j[2] = -1f }
        2 -> j[0] = 1 - 2 * y[0]
        3 -> { j[0] = -2 * t; dt[0] = -2 * y[0] }
        5 -> { j[0] = -501f; j[1] = 500f; j[2] = 500f; j[3] = -501f }
        6 -> { val g = trig(t.toDouble()); j[0] = -10000f; dt[0] = 10000 * g[1].toFloat() - g[0].toFloat() }
        else -> throw AssertionError(p)
    }
}

private fun append(a: MutableList<Double>, v: Any?) {
    when (v) {
        null -> return
        is Number -> a.add(v.toDouble())
        is Event -> { a.add(v.found().toDouble()); a.add(v.t()); append(a, v.stats()) }
        is EventFloat -> { a.add(v.found().toDouble()); a.add(v.t().toDouble()); append(a, v.stats()) }
        is Stats -> listOf(v.steps(), v.accepted(), v.rejected(), v.evaluations(), v.jacobians())
            .forEach { a.add(it.toDouble()) }
        else -> for (i in 0 until JArray.getLength(v)) a.add((JArray.get(v, i) as Number).toDouble())
    }
}

private val FACADE: Class<*> = Class.forName("com.ricemath.ode.kotlin.OdeKt")

private fun publicMethods(): List<Method> = FACADE.declaredMethods.filter { !it.isSynthetic }

private class Call(row: List<String>) {
    val single = row[1] == "f32"
    val name = NAMES[row[2].toInt()]
    val data = decode(row[4])
    val v = HashMap<String, Any>()
    var pos = 0
    fun take() = data[pos++]
    fun count() = take().toInt()
    fun number(n: Double): Any = if (single) n.toFloat() else n
    fun zero(n: Int): Any = if (single) FloatArray(n) else DoubleArray(n)
    fun vector(n: Int): Any {
        val a = zero(n)
        for (i in 0 until n) JArray.set(a, i, number(take()))
        return a
    }
    fun indices(n: Int) = LongArray(n) { take().toLong() }
    fun put(key: String, value: Any) { v[key] = value }
    fun options() {
        val r = take(); val a = take(); val f = take(); val m = take(); val steps = count()
        put("options", if (single) OptionsFloat(r.toFloat(), a.toFloat(), f.toFloat(), m.toFloat(), steps) else Options(r, a, f, m, steps))
    }
    fun rhsOf(p: Int) = put("f", if (single) rhsFloat(p) else rhs(p))
    fun jacOf(p: Int) = put("jac", if (single) jacFloat(p) else jac(p))
    fun eventOf(p: Int) {
        val i = if (p == 4) 1 else 0
        if (single) put("g", EventFnFloat { _, y -> if (p == 0) y[0] - 0.5f else y[i] })
        else put("g", EventFn { _, y -> if (p == 0) y[0] - 0.5 else y[i] })
    }
    fun invoke(): Any? {
        var wanted = name
        if (single && name in setOf("bandLen", "rosenbrock23WorkLen", "rosenbrock23FdWorkLen")) wanted += "Float"
        for (m in publicMethods()) {
            if (m.name != wanted) continue
            val types = m.parameterTypes
            val floatMethod = types.any { it == java.lang.Float.TYPE || it == FloatArray::class.java || it.simpleName.endsWith("Float") }
            val hasPrecision = types.any { it == java.lang.Double.TYPE || it == DoubleArray::class.java || it.simpleName in setOf("Options", "Accepted", "Rhs") }
            if ((floatMethod || hasPrecision) && floatMethod != single) continue
            val args = arrayOfNulls<Any>(types.size)
            for ((i, p) in m.parameters.withIndex()) {
                var x = v[p.name] ?: throw AssertionError("$name missing ${p.name}")
                val t = p.type
                if (x is Number) {
                    x = when (t) {
                        java.lang.Long.TYPE -> x.toLong()
                        java.lang.Integer.TYPE -> x.toInt()
                        java.lang.Float.TYPE -> x.toFloat()
                        java.lang.Double.TYPE -> x.toDouble()
                        else -> x
                    }
                }
                args[i] = x
            }
            try {
                return m.invoke(null, *args)
            } catch (e: InvocationTargetException) {
                throw e.cause ?: e
            }
        }
        throw AssertionError("No overload: $name single=$single")
    }
    fun run(): List<Double> {
        val out = ArrayList<Double>()
        if (name in setOf("workLen", "richardsonWorkLen", "bandLen", "rosenbrock23WorkLen", "rosenbrock23FdWorkLen")) {
            if (name == "workLen" || name == "richardsonWorkLen") put("stages", count().toLong())
            put("n", count().toLong())
            if (name == "bandLen") { put("kl", count().toLong()); put("ku", count().toLong()) }
            append(out, invoke()); return out
        }
        if (name.startsWith("lu") || name.startsWith("bandLu") || name == "matrixNorm1") {
            val n = count(); put("n", n.toLong())
            val band = name.startsWith("band")
            val kl = if (band) count() else 0
            val ku = if (band) count() else 0
            put("kl", kl.toLong()); put("ku", ku.toLong())
            if (name == "luRcond1") put("anorm", number(take()))
            val key = if (band) "ab" else "a"
            put(key, vector(if (band) n * (2 * kl + ku + 1) else n * n))
            val factor = name.contains("Factor"); val solve = name.contains("Solve")
            if (name != "matrixNorm1") put("pivots", if (factor) LongArray(n) else indices(n))
            if (solve) put("b", vector(n))
            put("work", zero(2 * n))
            val result = invoke()
            if (factor) { append(out, v[key]); append(out, v["pivots"]) } else append(out, if (solve) v["b"] else result)
            return out
        }
        if (name == "errorNorm") {
            put("atol", number(take())); put("rtol", number(take()))
            val n = count(); put("n", n.toLong())
            put("err", vector(n)); put("y0", vector(n)); put("y1", vector(n))
            append(out, invoke()); return out
        }
        if (name == "hermite") {
            val t = take(); val t0 = take(); val t1 = take(); val n = count()
            val y0 = vector(n); val y1 = vector(n); val f0 = vector(n); val f1 = vector(n)
            put("step", if (single) AcceptedFloat(t0.toFloat(), t1.toFloat(), y0 as FloatArray, y1 as FloatArray, f0 as FloatArray, f1 as FloatArray, n.toLong())
                else Accepted(t0, t1, y0 as DoubleArray, y1 as DoubleArray, f0 as DoubleArray, f1 as DoubleArray, n.toLong()))
            put("t", number(t)); put("out", zero(n)); invoke(); append(out, v["out"]); return out
        }
        if (name == "step") {
            put("method", count()); rhsOf(count()); put("t", number(take())); put("h", number(take()))
            val n = count(); put("n", n.toLong()); put("y", vector(n)); put("k", vector(data.size - pos))
            put("yNew", zero(n)); put("err", zero(n))
            invoke(); append(out, v["yNew"]); append(out, v["err"]); return out
        }
        val initial = name == "initialStep"
        val observer = name == "solveWith"
        val event = name.startsWith("solveEvent")
        val analytic = name == "rosenbrock23" || name == "rosenbrock23Step"
        if (name.startsWith("solve")) put("method", count())
        rhsOf(count())
        if (observer) { count(); put("observe", if (single) ObserverFloat { false } else Observer { false }) }
        if (analytic) jacOf(count())
        if (event) eventOf(count())
        if (name == "fdJacobian") put("t", number(take()))
        else if (name == "rosenbrock23Step") { put("t", number(take())); put("h", number(take())) }
        else {
            put("t0", number(take())); if (name != "solveDense") put("t1", number(take()))
            if (initial) put("q", count())
            if (name == "solveFixed" || name == "solveFixedRichardson") put("steps", count()) else options()
            if (name == "solveEventDir") put("direction", count())
        }
        val n = count()
        val times = if (name == "solveDense") count() else 0
        put("n", n.toLong()); put("y", vector(n))
        if (initial) { put("f0", vector(n)); put("work", zero(2 * n)); append(out, invoke()); return out }
        if (name == "solveDense") { put("tOut", vector(times)); put("yOut", zero(n * times)) }
        if (name == "fdJacobian") { put("f0", vector(n)); put("jy", zero(n * n)); put("jt", zero(n)) }
        if (name == "solveIntegral") put("integral", vector(n))
        if (name == "solveFixedRichardson") put("err", zero(n))
        put("pivots", LongArray(n))
        put("work", zero(if (name.startsWith("rosenbrock")) n * n + 12 * n else if (name == "fdJacobian") 2 * n else 16 * n))
        if (name == "rosenbrock23Step") put("out", zero(2 * n))
        val result = invoke()
        if (name == "fdJacobian") { append(out, v["jy"]); append(out, v["jt"]); return out }
        if (name == "rosenbrock23Step") { append(out, v["out"]); return out }
        if (name == "solveDense") append(out, v["yOut"])
        append(out, v["y"])
        if (v.containsKey("integral")) append(out, v["integral"])
        if (v.containsKey("err")) append(out, v["err"])
        append(out, result)
        return out
    }
}

private fun replay(path: String) {
    val lines = Files.readAllLines(Path.of(path))
    for (line in lines) if (line.startsWith("T\t")) {
        val f = line.split("\t")
        TRIG[java.lang.Long.parseUnsignedLong(f[1], 16)] = doubleArrayOf(
            java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(f[2], 16)),
            java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(f[3], 16)),
        )
    }
    var count = 0; var errors = 0; var end = -1
    val covered = HashSet<String>(); val names = HashSet<String>()
    for (line in lines) {
        if (line.startsWith("END ")) end = line.substring(4).toInt()
        if (!line.startsWith("R\t")) continue
        val row = line.split("\t"); val c = Call(row); val status = row[6].toInt()
        count++; covered.add(c.name + row[1]); names.add(c.name)
        try {
            val result = c.run()
            check(status == 0) { "expected error $line" }
            val expected = decode(row[5])
            check(result.size == expected.size) { "result length $line" }
            for (i in expected.indices) {
                // Same tolerance as the Java replay test: the IEEE bits are equal.
                check(result[i].toRawBits() == expected[i].toRawBits()) {
                    "${row[3]} ${c.name} ${row[1]} index $i got ${result[i]} expected ${expected[i]}"
                }
            }
        } catch (e: OdeException) {
            check(status != 0 && (e.detail().code() and 255) == status && (row[7] == "-" || row[7] == e.detail().field())) { "${row[3]} $e" }
            errors++
        }
    }
    check(count == end && count > 1000) { "END count $count vs $end" }
    check(covered.size >= 55 && errors > 0) { "function and error coverage ${covered.size}" }
    println("Kotlin replay: $count rows, ${covered.size} function/precision pairs, $errors expected errors; exact IEEE bits")
    val wrapped = publicMethods().map { it.name.removesuffix("Float") }.toSortedSet()
    for (w in wrapped) if (w !in names && w != "main") {
        println("no replay data: $w (the fixture stream has no rows for this function)")
    }
}

private fun wrapperSource(): String {
    val dir = ROOT.resolve("kotlin/src/main/kotlin/com/ricemath/ode/kotlin")
    Files.list(dir).use { s -> return s.filter { it.toString().endsWith(".kt") }.sorted().map { Files.readString(it) }.toList().joinToString("\n") }
}

private fun coverage() {
    val header = Files.readString(ROOT.resolve("capi/include/ricemath_ode.h"))
    val names = Regex("\\brm_ode_[a-z0-9_]+(?=\\s*\\()").findAll(header).map { it.value }.toSortedSet()
    check(names.isNotEmpty()) { "no function name found in the C headers" }
    val source = wrapperSource()
    val skipped = Files.readAllLines(ROOT.resolve("kotlin/not-in-this-package.tsv"))
        .filter { it.isNotBlank() }.associate { it.substringBefore('\t') to it.substringAfter('\t') }
    for ((name, reason) in skipped) check(reason.isNotBlank()) { "no reason for $name" }
    val missing = names.filter { !Regex("`" + it + "`").containsMatchIn(source) && it !in skipped }
    check(missing.isEmpty()) { "C functions with no Kotlin call and no line in not-in-this-package.tsv: $missing" }
    println("Kotlin coverage: ${names.size} C functions, ${names.count { it in skipped }} listed as not in this package")
}

private fun errors() {
    try {
        validateOptions(Options(-1.0, 1e-6, 0.0, Double.POSITIVE_INFINITY, 100000))
        throw AssertionError("expected an error")
    } catch (e: OdeException) {
        check(e.kind() == com.ricemath.ode.OdeException.Kind.INVALID_INPUT && e.detail().field() == "rtol") { "double error $e" }
    }
    try {
        validateOptions(OptionsFloat(-1f, 1e-6f, 0f, Float.POSITIVE_INFINITY, 100000))
        throw AssertionError("expected an error")
    } catch (e: OdeException) {
        check(e.kind().name == KIND_INVALID && e.detail().field() == "rtol") { "float error $e" }
    }
    validateOptions(defaultOptions())
    check(errorKindName(1) == errorKindName(1) && version().isNotEmpty()) { "version" }
    val y = doubleArrayOf(1.0)
    val work = DoubleArray(workLen(methodStages(DOPRI5), 1).toInt())
    solve(f = Rhs { _, s, r -> r[0] = -s[0] }, t0 = 0.0, t1 = 1.0, y = y, work = work)
    check(Math.abs(y[0] - Math.exp(-1.0)) < 1e-5) { "solve ${y[0]}" }
    try {
        solve(f = Rhs { _, s, r -> r[0] = -s[0] }, t0 = 0.0, t1 = 1.0, y = y, work = DoubleArray(1))
        throw AssertionError("expected an error for a short work array")
    } catch (e: OdeException) {
        check(e.kind().name == KIND_INVALID) { "work error $e" }
    }
    println("Kotlin errors: structured errors and the next call after an error")
}

private fun page() {
    val text = Files.readString(ROOT.resolve("kotlin/README.md"))
    check("<!-- package: in preparation -->" !in text) { "the page still says in preparation" }
    for (need in listOf("## Release notes", "<!-- user-page -->", "<!-- generated: begin functions -->", "```kotlin", "y(1) = 0.368")) {
        check(need in text) { "page lacks $need" }
    }
    for (bad in listOf("Maven Central", "Packagist", "NuGet", "Swift Package Index")) {
        check(!text.contains(bad) || text.contains("not on $bad")) { "page names $bad" }
    }
    val funcs = Regex("(?m)^fun (\\w+)\\(").findAll(wrapperSource()).map { it.groupValues[1].removesuffix("Float") }.toSortedSet()
    for (f in funcs) check("| `$f` |" in text) { "function $f has no line in the table of the page" }
    println("Kotlin page: ${funcs.size} functions in the table")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay(args[1])
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
}
