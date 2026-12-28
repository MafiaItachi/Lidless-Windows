use super::*;
use policy::{Result, Snapshot};
#[cfg(not(feature = "simulation"))]
pub const KEY: PCWSTR = w!(r"Software\LidlessWin");
#[cfg(feature = "simulation")]
pub const KEY: PCWSTR = w!(r"Software\LidlessRustSimulation");
const BACKUP: PCWSTR = w!("RestoreLid1");
const _: () = assert!(size_of::<Snapshot>() == 24);

pub struct Module(pub HMODULE);
impl Drop for Module {
    fn drop(&mut self) {
        unsafe {
            if !self.0.is_null() {
                FreeLibrary(self.0);
            }
        }
    }
}
impl Module {
    pub unsafe fn system(name: PCWSTR) -> Self {
        Self(LoadLibraryExW(
            name,
            null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        ))
    }
    pub unsafe fn symbol(&self, s: &[u8]) -> FARPROC {
        if self.0.is_null() {
            None
        } else {
            GetProcAddress(self.0, s.as_ptr())
        }
    }
}
pub unsafe fn detect() -> bool {
    let m = Module::system(w!("powrprof.dll"));
    let Some(f) = m.symbol(b"GetPwrCapabilities\0") else {
        return false;
    };
    let f: unsafe extern "system" fn(*mut SYSTEM_POWER_CAPABILITIES) -> u8 = transmute(f);
    let mut caps = zeroed();
    f(&mut caps) != 0 && caps.LidPresent != 0
}
pub unsafe fn lock() -> HANDLE {
    let m = CreateMutexW(null(), 0, w!(r"Local\LidlessWin-PlanLock-v1"));
    if !m.is_null() && matches!(WaitForSingleObject(m, 5000), WAIT_OBJECT_0 | WAIT_ABANDONED) {
        m
    } else {
        close(m);
        null_mut()
    }
}
fn handle(s: &[u16]) -> Option<HANDLE> {
    let mut n = 0u32;
    for &u in s {
        if !(48..=57).contains(&u) {
            return None;
        }
        n = n.checked_mul(10)?.checked_add((u - 48) as u32)?;
    }
    (n > 0).then_some(n as usize as HANDLE)
}
pub unsafe fn guard(s: &[u16]) -> u32 {
    let mut fields = s.split(|&u| u == 32).map(handle);
    let (Some(Some(stop)), Some(Some(parent)), None) =
        (fields.next(), fields.next(), fields.next())
    else {
        return 1;
    };
    priority(true);
    match WaitForMultipleObjects(2, [stop, parent].as_ptr(), 0, INFINITE) {
        WAIT_OBJECT_0 => 0,
        1 if WaitForSingleObject(stop, 0) != WAIT_OBJECT_0 => {
            priority(false);
            if !api::load_registry() {
                return 4;
            }
            let m = lock();
            if m.is_null() {
                return 2;
            }
            let ok = policy::restore(&System::new()).is_ok();
            ReleaseMutex(m);
            close(m);
            if ok {
                0
            } else {
                3
            }
        }
        1 => 0,
        _ => 1,
    }
}
pub struct System {
    done: Cell<HANDLE>,
}
impl System {
    pub fn new() -> Self {
        Self {
            done: Cell::new(null_mut()),
        }
    }
    pub unsafe fn disarm(&self) {
        let h = self.done.replace(null_mut());
        if !h.is_null() {
            SetEvent(h);
            close(h)
        }
    }
}
fn success(r: u32) -> Result<()> {
    if r == 0 {
        Ok(())
    } else {
        Err(())
    }
}
#[cfg(not(feature = "simulation"))]
unsafe fn library() -> Module {
    Module::system(w!("powrprof.dll"))
}
impl Plan for System {
    #[cfg(not(feature = "simulation"))]
    fn current(&self) -> Result<[u8; 16]> {
        unsafe {
            let m = library();
            let f: unsafe extern "system" fn(HKEY, *mut *mut GUID) -> u32 =
                transmute(m.symbol(b"PowerGetActiveScheme\0").ok_or(())?);
            let mut p = null_mut();
            success(f(null_mut(), &mut p))?;
            if p.is_null() {
                return Err(());
            }
            let id = transmute(*p);
            LocalFree(p.cast());
            Ok(id)
        }
    }
    #[cfg(not(feature = "simulation"))]
    fn read(&self, id: [u8; 16]) -> Result<[u32; 2]> {
        unsafe {
            let m = library();
            let plan: GUID = transmute(id);
            let mut a = [0; 2];
            for (i, name) in [b"PowerReadACValueIndex\0", b"PowerReadDCValueIndex\0"]
                .iter()
                .enumerate()
            {
                let f: unsafe extern "system" fn(
                    HKEY,
                    *const GUID,
                    *const GUID,
                    *const GUID,
                    *mut u32,
                ) -> u32 = transmute(m.symbol(*name).ok_or(())?);
                success(f(
                    null_mut(),
                    &plan,
                    &GUID_SYSTEM_BUTTON_SUBGROUP,
                    &GUID_LIDCLOSE_ACTION,
                    &mut a[i],
                ))?;
            }
            Ok(a)
        }
    }
    #[cfg(not(feature = "simulation"))]
    fn write(&self, id: [u8; 16], i: usize, v: u32) -> Result<()> {
        unsafe {
            let m = library();
            let plan: GUID = transmute(id);
            let f: unsafe extern "system" fn(
                HKEY,
                *const GUID,
                *const GUID,
                *const GUID,
                u32,
            ) -> u32 = transmute(
                m.symbol(if i == 0 {
                    b"PowerWriteACValueIndex\0"
                } else {
                    b"PowerWriteDCValueIndex\0"
                })
                .ok_or(())?,
            );
            success(f(
                null_mut(),
                &plan,
                &GUID_SYSTEM_BUTTON_SUBGROUP,
                &GUID_LIDCLOSE_ACTION,
                v,
            ))
        }
    }
    #[cfg(not(feature = "simulation"))]
    fn apply(&self, id: [u8; 16]) -> Result<()> {
        unsafe {
            let m = library();
            let plan: GUID = transmute(id);
            let f: unsafe extern "system" fn(HKEY, *const GUID) -> u32 =
                transmute(m.symbol(b"PowerSetActiveScheme\0").ok_or(())?);
            success(f(null_mut(), &plan))
        }
    }
    #[cfg(feature = "simulation")]
    fn current(&self) -> Result<[u8; 16]> {
        Ok([1; 16])
    }
    #[cfg(feature = "simulation")]
    fn read(&self, _: [u8; 16]) -> Result<[u32; 2]> {
        unsafe { Ok([registry(KEY, w!("AC"), 1), registry(KEY, w!("DC"), 2)]) }
    }
    #[cfg(feature = "simulation")]
    fn write(&self, _: [u8; 16], i: usize, v: u32) -> Result<()> {
        unsafe {
            save([w!("AC"), w!("DC")][i], v);
        }
        Ok(())
    }
    #[cfg(feature = "simulation")]
    fn apply(&self, _: [u8; 16]) -> Result<()> {
        Ok(())
    }
    fn saved(&self) -> Result<Option<Snapshot>> {
        unsafe {
            let mut s: Snapshot = zeroed();
            let mut n = 24;
            match RegGetValueW(
                HKEY_CURRENT_USER,
                KEY,
                BACKUP,
                RRF_RT_REG_BINARY,
                null_mut(),
                (&mut s as *mut Snapshot).cast(),
                &mut n,
            ) {
                ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Ok(None),
                0 if n == 24 => Ok(Some(s)),
                _ => Err(()),
            }
        }
    }
    fn save(&self, s: Snapshot) -> Result<()> {
        unsafe {
            success(RegSetKeyValueW(
                HKEY_CURRENT_USER,
                KEY,
                BACKUP,
                REG_BINARY,
                (&s as *const Snapshot).cast(),
                24,
            ))
        }
    }
    fn clear(&self) -> Result<()> {
        unsafe { success(RegDeleteKeyValueW(HKEY_CURRENT_USER, KEY, BACKUP)) }
    }
    fn arm(&self) -> Result<()> {
        unsafe {
            let sa = SECURITY_ATTRIBUTES {
                nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: null_mut(),
                bInheritHandle: 1,
            };
            let parent = OpenProcess(0x100000, 1, GetCurrentProcessId());
            let done = CreateEventW(&sa, 1, 0, null());
            let mut cmd = command();
            cmd.add(" --guard ");
            cmd.num(done as usize as u32);
            cmd.push(32);
            cmd.num(parent as usize as u32);
            let mut si: STARTUPINFOW = zeroed();
            si.cb = size_of::<STARTUPINFOW>() as u32;
            let mut pi = zeroed();
            let ok = !parent.is_null()
                && !done.is_null()
                && CreateProcessW(
                    path().as_ptr(),
                    cmd.0.as_mut_ptr(),
                    null(),
                    null(),
                    1,
                    0,
                    null(),
                    null(),
                    &si,
                    &mut pi,
                ) != 0;
            close(parent);
            if !ok {
                close(done);
                return Err(());
            }
            close(pi.hThread);
            close(pi.hProcess);
            self.done.set(done);
            Ok(())
        }
    }
}
#[cfg(feature = "simulation")]
pub unsafe fn crash_test() -> ! {
    let p = System::new();
    if lock().is_null() {
        ExitProcess(6)
    }
    save(w!("AC"), 1);
    save(w!("DC"), 2);
    if policy::enable(&p).is_err() || p.read([1; 16]) != Ok([0, 0]) {
        ExitProcess(8)
    }
    TerminateProcess(GetCurrentProcess(), 77);
    ExitProcess(9)
}
