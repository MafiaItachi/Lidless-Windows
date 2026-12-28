// x86-64 Windows ABI enters with the direction flag clear. These two
// compiler-emitted operations are the only CRT imports the linker would
// otherwise add to the no_std executable. The compiler saves RDI and RSI.
use core::arch::asm;
#[no_mangle]
pub unsafe extern "C" fn memcpy(dst: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    asm!("rep movsb",inout("rdi") dst=>_, inout("rsi") src=>_,inout("rcx") n=>_,options(nostack,preserves_flags));
    dst
}
#[no_mangle]
pub unsafe extern "C" fn memset(dst: *mut u8, v: i32, n: usize) -> *mut u8 {
    asm!("rep stosb",inout("rdi") dst=>_,in("al") v as u8,inout("rcx") n=>_,options(nostack,preserves_flags));
    dst
}
