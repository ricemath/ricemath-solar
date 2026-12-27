// Tests of the Kotlin package. Run: java ... TestMainKt <coverage|replay|errors|page>
import com.ricemath.solar.Measured
import com.ricemath.solar.SolarException
import com.ricemath.solar.UncertainResult
import com.ricemath.solar.kotlin.bulkCall
import com.ricemath.solar.kotlin.bulkCallStats
import com.ricemath.solar.kotlin.relativeAirMass
import com.ricemath.solar.kotlin.rossTemperaturePropagate
import com.ricemath.solar.kotlin.statsOptions
import java.io.File
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method

private val solarClass: Class<*> = Class.forName("com.ricemath.solar.kotlin.SolarKt")
private val dbl: Class<*> = Double::class.javaPrimitiveType!!
private val flt: Class<*> = Float::class.javaPrimitiveType!!
private val int: Class<*> = Int::class.javaPrimitiveType!!

private fun check(condition: Boolean, message: String) {
    if (!condition) throw AssertionError(message)
}

private fun camel(name: String): String {
    val result = StringBuilder()
    var upper = false
    for (c in name) {
        if (c == '_') upper = true else { result.append(if (upper) c.uppercaseChar() else c); upper = false }
    }
    return result.toString()
}

private const val MAIN = "kotlin/src/main/kotlin/com/ricemath/solar/kotlin"

private fun headerNames(): Set<String> {
    val names = sortedSetOf<String>()
    for (header in File("capi/include").listFiles { f -> f.name.endsWith(".h") }!!.sortedBy { it.name }) {
        Regex("\\b(rm_solar_\\w+)\\(").findAll(header.readText()).forEach { names.add(it.groupValues[1]) }
    }
    return names
}

/** C names that a wrapper function names in its KDoc and calls: the delegate call is in the same block. */
private fun wrappedNames(): Set<String> {
    val found = HashSet<String>()
    for (file in File(MAIN).listFiles { f -> f.name.endsWith(".kt") }!!) {
        for (block in file.readText().split("\n\n")) {
            if (!Regex("\\n\\s+Java\\w+\\.\\w+\\(").containsMatchIn(block)) continue
            Regex("`(rm_solar_\\w+)`").findAll(block).forEach { found.add(it.groupValues[1]) }
        }
    }
    return found
}

private fun listedNames(): Set<String> =
    File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }.map {
        val parts = it.split("\t")
        check(parts.size == 2 && parts[1].isNotBlank(), "line of not-in-this-package.tsv needs a function, a tab and a reason: $it")
        "rm_solar_" + parts[0]
    }.toSet()

private fun coverage() {
    val names = headerNames()
    check(names.isNotEmpty(), "no function name found in the C headers")
    val wrapped = wrappedNames()
    val listed = listedNames()
    val missing = names.filter { it !in wrapped && it !in listed }
    check(missing.isEmpty(), "no Kotlin call and no line in not-in-this-package.tsv for: $missing")
    val stale = listed.filter { it !in names }
    check(stale.isEmpty(), "not-in-this-package.tsv names no function of the headers: $stale")
    println("coverage ok: ${names.size - listed.size} C functions wrapped, ${listed.size} listed with a reason")
}

private fun numbers(bits: String): DoubleArray =
    if (bits == "-") DoubleArray(0)
    else bits.split(",").map { java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(it, 16)) }.toDoubleArray()

private fun record(type: Class<*>, args: DoubleArray, start: Int): Any {
    val fields = type.recordComponents
    val types = Array<Class<*>>(fields.size) { dbl }
    val values = Array<Any>(fields.size) { args[start + it] }
    return type.getConstructor(*types).newInstance(*values)
}

private fun arguments(method: Method, flat: DoubleArray): Array<Any> {
    val types = method.parameterTypes
    val args = ArrayList<Any>()
    var offset = 0
    for (type in types) {
        if (type.isRecord) {
            args.add(record(type, flat, offset))
            offset += type.recordComponents.size
        } else if (type.isArray) {
            val length = if (method.name == "sapmIam") flat.size - 1 else (flat.size - 1) / 2
            if (type == DoubleArray::class.java) args.add(flat.copyOfRange(offset, offset + length))
            else args.add(FloatArray(length) { flat[offset + it].toFloat() })
            offset += length
        } else {
            args.add(
                when (type) {
                    int -> flat[offset].toInt()
                    flt -> flat[offset].toFloat()
                    else -> flat[offset]
                },
            )
            offset++
        }
    }
    check(offset == flat.size, "argument length $method")
    return args.toTypedArray()
}

private fun isMeasured(t: Class<*>) = t == Measured::class.java || t == Array<Measured>::class.java

private fun method(name: String, single: Boolean): Method =
    solarClass.methods.first { m ->
        m.parameterTypes.none { isMeasured(it) } && m.name == camel(name) &&
            m.parameterTypes.any { it == flt } == single
    }

private fun replayStream(path: String): Set<String> {
    val wasm = File("wasm/src/lib.rs").readText().split("];", limit = 2)[0]
    val names = Regex("c\"(\\w+)\"").findAll(wasm).map { it.groupValues[1] }.toList()
    var rows = 0
    var end = -1
    val covered = HashSet<String>()
    for (line in File(path).readLines()) {
        if (line.startsWith("END ")) { end = line.substring(4).toInt(); continue }
        check(end == -1, "trailing stream data")
        val c = line.split("\t")
        check(c.size == 8 && c[0] == "R", "bad stream row")
        val name = names[c[2].toInt()]
        val single = c[1] == "f32"
        val m = method(name, single)
        val args = arguments(m, numbers(c[4]))
        var status = c[6].toInt()
        if (name == "table_iam" && status == 0x301 && c[7] == "values") status = 0x401
        try {
            val result = m.invoke(null, *args)
            check(status == 0, "expected failure $line")
            val expected = numbers(c[5])
            val actual: List<Any?> =
                if (result.javaClass.isRecord) result.javaClass.recordComponents.map { it.accessor.invoke(result) }
                else listOf(result)
            check(actual.size == expected.size, "output length")
            for (i in actual.indices) {
                val got = (actual[i] as Number).toDouble()
                check(java.lang.Double.doubleToLongBits(got) == java.lang.Double.doubleToLongBits(expected[i]), "bits differ $line actual=$got")
            }
        } catch (wrapped: InvocationTargetException) {
            val error = wrapped.cause as? SolarException ?: throw wrapped
            check(status != 0 && error.kind().ordinal == (status and 255), "kind $line")
            check(error.position() == (if (status >= 256) (status ushr 8) - 1 else -1), "position $line")
            check(error.field() == (if (c[7] == "-") "" else c[7]), "field $line")
            check(error.message!!.contains(error.kind().name), "error message")
        }
        covered.add(camel(name))
        rows++
    }
    check(rows > 0 && rows == end, "incomplete stream")
    println("replay: $rows rows agree bit for bit, in double and in float, including errors")
    return covered
}

private fun close(got: Double, want: Double, floor: Double) =
    got == want || Math.abs(got - want) <= 1e-9 * Math.abs(want) || Math.abs(got - want) <= floor

private fun replayUncertain() {
    val lines = File("tests/data/uncertain_reference.tsv").readLines()
    var replayed = 0
    var skipped = 0
    for (line in lines.drop(1)) {
        val f = line.split("\t")
        var arity = 0
        while (arity < 7 && f[2 + arity] != "-") arity++
        val m = solarClass.methods.firstOrNull {
            it.name == camel(f[0]) && it.parameterCount == arity && it.parameterTypes[0] == Measured::class.java
        }
        if (m == null) { skipped++; continue }
        val input = Array<Any>(arity) { Measured(f[2 + it].toDouble(), f[9 + it].toDouble()) }
        val g = DoubleArray(arity) { f[16 + it].toDouble() }
        val big = g.maxOfOrNull { Math.abs(it) } ?: 0.0
        val r = try { m.invoke(null, *input) as UncertainResult } catch (e: InvocationTargetException) {
            throw AssertionError("${f[0]} point ${f[1]}: ${e.cause?.message}", e.cause)
        }
        val where = "${f[0]} point ${f[1]}"
        val seam = r.warnings().any { it.startsWith("near_limit") && it.contains("seam") }
        if (!seam) {
            check(close(r.stdDev(), f[23].toDouble(), 0.0), "$where stdDev ${r.stdDev()} vs ${f[23]}")
            for (i in 0 until arity) check(close(r.gradient()[i], g[i], 1e-12 * big), "$where gradient $i: ${r.gradient()[i]} vs ${g[i]}")
        }
        check(r.gradient().size == arity, "$where gradient length")
        replayed++
    }
    check(replayed >= 80, "rows replayed: $replayed")
    println("replay: $replayed standard deviation rows agree, $skipped without a same-arity function")
}

private fun replay() {
    val results = System.getenv("RICEMATH_SOLAR_RESULTS") ?: throw AssertionError("RICEMATH_SOLAR_RESULTS names no replay file")
    val covered = replayStream(results)
    val names = solarClass.declaredMethods.filter { m -> m.parameterTypes.none { isMeasured(it) } }.map { it.name }.toSortedSet()
    for (name in names) {
        if (name !in covered) println("no replay data: $name (the replay data of the Java tests has no row for it)")
    }
    replayUncertain()
}

private fun expectFailure(what: String, block: () -> Unit, test: (Throwable) -> Boolean) {
    val error = try { block(); null } catch (e: Throwable) { e }
    check(error != null && test(error), "$what: wrong or no exception: $error")
}

private fun errors() {
    expectFailure("negative zenith", { relativeAirMass(zenith = -1.0) }) {
        it is SolarException && it.kind() == SolarException.Kind.INVALID_INPUT && it.field() == "zenith" &&
            it.message!!.contains("INVALID_INPUT")
    }
    expectFailure("negative standard deviation", { Measured(1.0, -1.0) }) { it is IllegalArgumentException }
    expectFailure("wrong corr length", { rossTemperaturePropagate(DoubleArray(3), DoubleArray(3), DoubleArray(2)) }) {
        it is IllegalArgumentException
    }
    expectFailure("wrong values length", { rossTemperaturePropagate(DoubleArray(1), DoubleArray(1)) }) {
        it is IllegalArgumentException
    }
    expectFailure("unknown bulk name", { bulkCall("no_such_function", arrayOf(DoubleArray(1)), DoubleArray(1), IntArray(1)) }) {
        it is IllegalArgumentException
    }
    val ok = relativeAirMass(Measured(30.0, 0.5))
    check(ok.isAvailable && ok.stdDev() > 0.0 && ok.gradient().size == 1, "uncertain result")
    val out = DoubleArray(2)
    val status = IntArray(2)
    val stats = bulkCallStats("relative_air_mass", arrayOf(doubleArrayOf(30.0, -1.0)), out, status, statsOptions(summary = true))
    check(status[0] == 0 && status[1] != 0 && out[1].isNaN(), "bad row has NaN and a code")
    check(stats.summary().count() == 1L && stats.summary().failed() == 1L, "summary counts the failed row")
    println("errors ok")
}

private fun run(command: List<String>): String {
    val process = ProcessBuilder(command).redirectErrorStream(true).start()
    val output = String(process.inputStream.readAllBytes())
    check(process.waitFor() == 0, "$command\n$output")
    return output
}

private fun page() {
    val page = File("kotlin/README.md").readText()
    check(!page.lines().contains("<!-- package: in preparation -->"), "page still says in preparation")
    val example = Regex("```kotlin\\n(.*?)```", RegexOption.DOT_MATCHES_ALL).find(page) ?: throw AssertionError("no example")
    val expected = Regex("```text\\n(.*?)```", RegexOption.DOT_MATCHES_ALL).find(page) ?: throw AssertionError("no output")
    val dir = File("target/kotlin/page")
    dir.mkdirs()
    File(dir, "Example.kt").writeText(example.groupValues[1])
    val kotlinc = System.getenv("KOTLINC") ?: "kotlinc"
    val stdlib = System.getenv("KOTLIN_STDLIB") ?: throw AssertionError("KOTLIN_STDLIB names no jar")
    val java = File(System.getProperty("java.home"), "bin/java").path
    val cp = "target/kotlin/java:target/kotlin/classes"
    run(listOf(kotlinc, "-Werror", "-jvm-target", "22", "-cp", cp, "-d", "target/kotlin/page/classes", File(dir, "Example.kt").path))
    val lib = File("target/release", System.mapLibraryName("ricemath_solar_capi")).absolutePath
    val actual = run(listOf(java, "--enable-native-access=ALL-UNNAMED", "-Dricemath.solar.lib=$lib",
        "-cp", "$cp:target/kotlin/page/classes:$stdlib", "ExampleKt"))
    check(actual.replace("\r\n", "\n") == expected.groupValues[1], "example output differs: $actual")
    val tsv = File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }.map { it.split("\t")[0] }
    for (name in tsv) check(page.contains("rm_solar_$name"), "the page does not name the unwrapped function $name")
    val names = File(MAIN, "Solar.kt").readText().lines().filter { it.startsWith("fun ") }
        .map { it.removePrefix("fun ").substringBefore("(") }.toSet()
    for (name in names) check(page.contains("`$name`"), "the page has no table line for $name")
    for (name in listOf("bulkCall", "bulkCallStats", "bulkMerge", "bulkCallsMade")) {
        check(page.contains("`$name`"), "the page has no line for $name")
    }
    println("page ok: example output agrees, ${names.size} functions in the table")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("usage: TestMainKt coverage|replay|errors|page")
    }
}
