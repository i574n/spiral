#if os(Windows)
import CRT
import WinSDK
#else
import Glibc
#endif
func spiral_main() -> Int32 {
    return 0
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
