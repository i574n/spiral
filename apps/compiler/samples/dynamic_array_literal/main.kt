fun sp_method0(p0: Array<Int>, p1: Int): Int {
    var v0: Array<Int> = p0
    var v1: Int = p1
    var v2: Int = 0
    v2 = v0.size
    var v3: Int = 0
    v3 = (v1 + v2)
    var v4: Int = 0
    v4 = (v3 - 11757)
    return v4
}
fun spiral_main(): Int {
    val v0: Array<Int> = arrayOf<Int>(3, 5, 7, 11)
    val v1: Int = 3
    var v2: Int = 0
    v2 = v0[0]
    var v3: Int = 0
    v3 = v0[1]
    var v4: Int = 0
    v4 = (10 * v3)
    val v5: Int = (v2 + v4)
    val v6: Int = v0[2]
    val v7: Int = (100 * v6)
    val v8: Int = (v5 + v7)
    val v9: Int = v0[v1]
    val v10: Int = (1000 * v9)
    val v11: Int = (v8 + v10)
    return sp_method0(v0, v11)
}
fun main() {
    var spiral_exit_code = 0
    val spiral_thread = Thread(null, { spiral_exit_code = spiral_main() }, "spiral_main", 1L shl 30)
    spiral_thread.start()
    spiral_thread.join()
    System.exit(spiral_exit_code)
}
