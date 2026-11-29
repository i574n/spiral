#if os(Windows)
import CRT
import WinSDK
#else
import Glibc
#endif
final class SpiralArray<T> {
    var items: [T]
    init(_ items: [T]) { self.items = items }
}
func sp_method0(_ p0: SpiralArray<Int32>, _ p1: Int32) -> Int32 {
    var v0: SpiralArray<Int32> = p0
    var v1: Int32 = p1
    var v2: Int32 = 0
    v2 = Int32(v0.items.count)
    var v3: Int32 = 0
    v3 = (v1 &+ v2)
    var v4: Int32 = 0
    v4 = (v3 &- 11757)
    return v4
}
func spiral_main() -> Int32 {
    let v0: SpiralArray<Int32> = SpiralArray<Int32>([3, 5, 7, 11])
    let v1: Int32 = 3
    var v2: Int32 = 0
    v2 = v0.items[Int(0)]
    var v3: Int32 = 0
    v3 = v0.items[Int(1)]
    var v4: Int32 = 0
    v4 = (10 &* v3)
    let v5: Int32 = (v2 &+ v4)
    let v6: Int32 = v0.items[Int(2)]
    let v7: Int32 = (100 &* v6)
    let v8: Int32 = (v5 &+ v7)
    let v9: Int32 = v0.items[Int(v1)]
    let v10: Int32 = (1000 &* v9)
    let v11: Int32 = (v8 &+ v10)
    return sp_method0(v0, v11)
}
nonisolated(unsafe) var spiral_exit_code: Int32 = 0
#if os(Windows)
let spiral_thread = CreateThread(nil, 1 << 30, { _ in spiral_exit_code = spiral_main(); return 0 }, nil, DWORD(STACK_SIZE_PARAM_IS_A_RESERVATION), nil)
WaitForSingleObject(spiral_thread, INFINITE)
#else
var spiral_attr = pthread_attr_t()
_ = pthread_attr_init(&spiral_attr)
_ = pthread_attr_setstacksize(&spiral_attr, 1 << 30)
var spiral_tid = pthread_t()
_ = pthread_create(&spiral_tid, &spiral_attr, { _ in spiral_exit_code = spiral_main(); return nil }, nil)
_ = pthread_join(spiral_tid, nil)
#endif
exit(spiral_exit_code)
