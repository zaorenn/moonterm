//! The taskbar Jump List: right-click MoonTerm on the taskbar → "New Window".
//!
//! (MoonTerm) The UI library builds its Jump List on a pool thread where COM was never started: `CoCreateInstance` fails with
//! CO_E_NOTINITIALIZED (logged at every start) and the entry never appeared. MoonTerm builds the list itself, with COM started,
//! relaunching MoonTerm with the same `--dock-action 0` the startup parser turns into a new window.
//!
//! Windows keeps a Jump List once it is committed, and building one loads the shell's COM servers (6 MB that stay in the process).
//! So the list is written only when it is new or the program moved (a mark beside the config names the program it points at),
//! and by a short-lived `moonterm --jump-list` of its own: the terminal never carries that memory.

use windows::{
    Win32::{
        Foundation::PROPERTYKEY,
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
            StructuredStorage::PROPVARIANT,
        },
        UI::Shell::{
            Common::{IObjectArray, IObjectCollection},
            DestinationList, EnumerableObjectCollection, ICustomDestinationList, IShellLinkW,
            PropertiesSystem::IPropertyStore, ShellLink,
        },
    },
    core::{GUID, HSTRING, Interface},
};

/// System.Title, the name a Jump List shows for a task.
const PKEY_TITLE: PROPERTYKEY =
    PROPERTYKEY { fmtid: GUID::from_u128(0xf29f85e0_4ff9_1068_ab91_08002b27b3d9), pid: 2 };

/// The flag the helper run is started with.
pub const FLAG: &str = "--jump-list";
const TITLE: &str = "New Window";
const ARGS: &str = "--dock-action 0";
/// Bumped when the list's entries change, so an old list is written again.
const SHAPE: &str = "1";

fn mark() -> Option<std::path::PathBuf> {
    Some(std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("moonterm").join("jump-list"))
}

fn wanted() -> Option<String> {
    Some(format!("{SHAPE}\n{}", std::env::current_exe().ok()?.display()))
}

/// What the mark says decides: write the list only when it is not the one this program would write.
fn stale(mark: Option<&str>, wanted: &str) -> bool {
    mark.map(str::trim_end) != Some(wanted)
}

/// Starts the helper when the list is missing or out of date. Costs one file read otherwise.
pub fn install() {
    let (Some(mark), Some(wanted)) = (mark(), wanted()) else { return };
    if !stale(std::fs::read_to_string(&mark).ok().as_deref(), &wanted) {
        return;
    }
    let Ok(exe) = std::env::current_exe() else { return };
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    if let Err(error) = std::process::Command::new(exe).arg(FLAG).creation_flags(CREATE_NO_WINDOW).spawn() {
        log::warn!("Jump List helper: {error}");
    }
}

/// The helper run: writes the list and the mark, then the process ends.
pub fn write() -> anyhow::Result<()> {
    build(TITLE, ARGS)?;
    if let (Some(mark), Some(wanted)) = (mark(), wanted()) {
        if let Some(dir) = mark.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(mark, wanted)?;
    }
    Ok(())
}

fn build(title: &str, args: &str) -> anyhow::Result<()> {
    let exe = HSTRING::from(std::env::current_exe()?.as_os_str());
    // SAFETY: COM is started and ended on this thread; every interface is released before CoUninitialize.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let made = (|| -> windows::core::Result<()> {
            let list: ICustomDestinationList = CoCreateInstance(&DestinationList, None, CLSCTX_INPROC_SERVER)?;
            let mut slots = 0u32;
            let _removed: IObjectArray = list.BeginList(&mut slots)?;
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            link.SetPath(&exe)?;
            link.SetArguments(&HSTRING::from(args))?;
            link.SetDescription(&HSTRING::from(title))?;
            link.SetIconLocation(&exe, 0)?;
            let store: IPropertyStore = link.cast()?;
            store.SetValue(&PKEY_TITLE, &PROPVARIANT::from(title))?;
            store.Commit()?;
            let tasks: IObjectCollection = CoCreateInstance(&EnumerableObjectCollection, None, CLSCTX_INPROC_SERVER)?;
            tasks.AddObject(&link)?;
            list.AddUserTasks(&tasks.cast::<IObjectArray>()?)?;
            list.CommitList()
        })();
        CoUninitialize();
        Ok(made?)
    }
}

#[cfg(test)]
mod tests {
    use super::stale;

    #[test]
    fn the_list_is_written_again_only_when_it_is_new_or_points_elsewhere() {
        let here = "1\nC:\\Apps\\MoonTerm\\moonterm.exe";
        assert!(stale(None, here));
        assert!(!stale(Some(here), here));
        assert!(!stale(Some("1\nC:\\Apps\\MoonTerm\\moonterm.exe\r\n"), here));
        assert!(stale(Some("1\nD:\\Old\\moonterm.exe"), here));
        assert!(stale(Some("0\nC:\\Apps\\MoonTerm\\moonterm.exe"), here));
    }
}
