//! Finding files through the index Windows already keeps. Nothing is indexed here.
use std::cmp::Reverse;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::time::Duration;
use windows::core::*;
use windows::Storage::Search::*;
use windows::Storage::*;
use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL};

#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub name: String,
    pub path: String,
    pub folder: bool,
}

/// Files and folders under the user's profile whose name contains every word of `query`.
pub fn search(query: &str, max: usize) -> Result<Vec<Hit>> {
    let Some((home, names)) = home().zip(names(query)) else { return Ok(vec![]) };
    find(&home, &names, max)
}

/// Instant shortcut for bare drive letters (`d:`, `e:`) or well-known user folders (`downloads`, `desktop`, ...).
pub fn drive_or_folder(query: &str) -> Option<(String, String)> {
    let q = query.trim().to_lowercase();
    let b = q.as_bytes();
    if b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        let letter = b[0].to_ascii_uppercase() as char;
        let path = format!("{letter}:\\");
        if Path::new(&path).exists() {
            return Some((format!("Drive {letter}:"), path));
        }
        return None;
    }
    let home = home()?;
    let (label, sub) = match q.as_str() {
        "downloads" | "download" => ("Downloads", "Downloads"),
        "desktop" => ("Desktop", "Desktop"),
        "documents" | "document" | "docs" => ("Documents", "Documents"),
        "pictures" | "photos" => ("Pictures", "Pictures"),
        "videos" => ("Videos", "Videos"),
        "music" => ("Music", "Music"),
        _ => return None,
    };
    let path = format!("{home}\\{sub}");
    Path::new(&path).is_dir().then(|| (label.to_string(), path))
}

/// Query a running voidtools Everything instance over Win32 `WM_COPYDATA` IPC (`EVERYTHING_IPC_WNDCLASS`).
/// Returns `None` when Everything is not running or refuses the IPC message, with zero extra RAM or bundling.
pub fn everything(query: &str, max: usize) -> Option<Vec<Hit>> {
    use std::cell::RefCell;
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::DataExchange::COPYDATASTRUCT;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, SendMessageW,
        HWND_MESSAGE, WINDOW_EX_STYLE, WINDOW_STYLE, WM_COPYDATA, WNDCLASSW,
    };

    const COPYDATA_QUERY_W: usize = 2;
    const REPLY_MSG: u32 = 0x534D_4556; // "SMEV"
    const FLAG_FOLDER: u32 = 0x0000_0001;

    thread_local! {
        static REPLY: RefCell<Option<Vec<Hit>>> = const { RefCell::new(None) };
    }

    unsafe fn read_wide_z(base: *const u8, offset: usize, total: usize) -> Option<String> {
        if offset >= total {
            return None;
        }
        let p = base.add(offset) as *const u16;
        let max_chars = (total - offset) / 2;
        let mut len = 0;
        while len < max_chars && *p.add(len) != 0 {
            len += 1;
        }
        Some(String::from_utf16_lossy(std::slice::from_raw_parts(p, len)))
    }

    unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        if msg == WM_COPYDATA {
            let cds = lp.0 as *const COPYDATASTRUCT;
            if !cds.is_null() && (*cds).dwData == REPLY_MSG as usize && !(*cds).lpData.is_null() {
                let total = (*cds).cbData as usize;
                let base = (*cds).lpData as *const u8;
                if total >= 28 {
                    let numitems = *(base.add(20) as *const u32) as usize;
                    let mut out = Vec::with_capacity(numitems.min(32));
                    for i in 0..numitems {
                        let item_off = 28 + i * 12;
                        if item_off + 12 > total {
                            break;
                        }
                        let flags = *(base.add(item_off) as *const u32);
                        let name_off = *(base.add(item_off + 4) as *const u32) as usize;
                        let path_off = *(base.add(item_off + 8) as *const u32) as usize;
                        let Some(name) = read_wide_z(base, name_off, total) else { continue };
                        let Some(dir) = read_wide_z(base, path_off, total) else { continue };
                        let full = if dir.is_empty() {
                            name.clone()
                        } else if dir.ends_with('\\') {
                            format!("{dir}{name}")
                        } else {
                            format!("{dir}\\{name}")
                        };
                        out.push(Hit { name, path: full, folder: flags & FLAG_FOLDER != 0 });
                    }
                    REPLY.with(|r| *r.borrow_mut() = Some(out));
                }
                return LRESULT(1);
            }
        }
        DefWindowProcW(hwnd, msg, wp, lp)
    }

    let q = query.trim();
    if q.is_empty() || max == 0 {
        return None;
    }
    unsafe {
        let ipc = windows::Win32::UI::WindowsAndMessaging::FindWindowW(w!("EVERYTHING_TASKBAR_NOTIFICATION"), None).ok()?;
        if ipc.0.is_null() {
            return None;
        }
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        let class = w!("SmoothEverythingIpc");
        let wc = WNDCLASSW { lpfnWndProc: Some(wnd_proc), hInstance: hinst.into(), lpszClassName: class, ..Default::default() };
        let _ = RegisterClassW(&wc);
        let reply_hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            class,
            w!(""),
            WINDOW_STYLE::default(),
            0, 0, 0, 0,
            Some(HWND_MESSAGE),
            None,
            Some(hinst.into()),
            None,
        ).ok()?;

        // Pack EVERYTHING_IPC_QUERYW: 5 DWORDs + null-terminated UTF-16 search string.
        let wide: Vec<u16> = q.encode_utf16().chain(std::iter::once(0)).collect();
        let mut buf: Vec<u8> = Vec::with_capacity(20 + wide.len() * 2);
        buf.extend_from_slice(&(reply_hwnd.0 as u32).to_le_bytes());
        buf.extend_from_slice(&REPLY_MSG.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes()); // search_flags
        buf.extend_from_slice(&0u32.to_le_bytes()); // offset
        buf.extend_from_slice(&(max as u32).to_le_bytes()); // max_results
        for u in &wide {
            buf.extend_from_slice(&u.to_le_bytes());
        }

        REPLY.with(|r| *r.borrow_mut() = None);
        let cds = COPYDATASTRUCT {
            dwData: COPYDATA_QUERY_W,
            cbData: buf.len() as u32,
            lpData: buf.as_mut_ptr() as _,
        };
        let _ = SendMessageW(ipc, WM_COPYDATA, Some(WPARAM(reply_hwnd.0 as usize)), Some(LPARAM(&cds as *const _ as isize)));
        let _ = DestroyWindow(reply_hwnd);
        REPLY.with(|r| r.borrow_mut().take())
    }
}

/// The path that was typed or pasted, also with the quotation marks of "Copy as path" and with `%APPDATA%`.
/// Whether it is there is not asked.
pub fn typed_path(query: &str) -> Option<String> {
    let q = query.trim().trim_matches('"').trim();
    let q = if q.starts_with('%') { crate::util::expand(q) } else { q.replace('/', "\\") };
    let b = q.as_bytes();
    let there = b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\' || q.strip_prefix(r"\\").is_some_and(|r| r.split('\\').filter(|p| !p.is_empty()).count() >= 2);
    there.then_some(q)
}
/// What is at such a path, then what is in that folder. Of a path that is not complete: what it can become.
pub fn at(path: &str, max: usize) -> Vec<Hit> {
    let p = Path::new(path);
    let hit = |p: &Path, folder| Hit { name: p.file_name().unwrap_or(p.as_os_str()).to_string_lossy().into_owned(), path: p.to_string_lossy().into_owned(), folder };
    let here = std::fs::metadata(p).ok();
    let mut out: Vec<Hit> = here.iter().map(|m| hit(p, m.is_dir())).collect();
    let (dir, start) = match (&here, p.parent()) {
        (Some(m), _) if m.is_dir() => (p, String::new()),
        (None, Some(dir)) => (dir, p.file_name().unwrap_or_default().to_string_lossy().to_lowercase()),
        _ => return out,
    };
    let mut inside: Vec<Hit> = std::fs::read_dir(dir).into_iter().flatten().flatten()
        .filter(|e| e.file_name().to_string_lossy().to_lowercase().starts_with(&start) && e.metadata().is_ok_and(|m| m.file_attributes() & 2 == 0))
        .map(|e| hit(&e.path(), e.path().is_dir()))
        .collect();
    inside.sort_by_key(|h| (!h.folder, h.name.to_lowercase()));
    out.extend(inside);
    out.truncate(max);
    out
}

/// The names under the profile are kept in a file, not in memory: a search reads it line by line.
fn list_file() -> PathBuf {
    crate::util::data_dir().join("files.idx")
}
static READING: AtomicBool = AtomicBool::new(false);

/// What programs make for themselves and nobody looks for by name.
fn junk(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, e)| ["o", "obj", "rmeta", "rlib", "pdb", "ilk", "pyc", "tmp"].iter().any(|j| e.eq_ignore_ascii_case(j)))
}

/// Read the names again, in the background, if the file is older than ten minutes.
pub fn warm() {
    let age = std::fs::metadata(list_file()).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
    if age.is_some_and(|a| a < Duration::from_secs(600)) || READING.swap(true, SeqCst) {
        return;
    }
    crate::util::thread("file names", || {
        unsafe {
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
        }
        if let Some(h) = home() {
            let (to, part) = (list_file(), list_file().with_extension("part"));
            let written = std::fs::File::create(&part).and_then(|f| {
                let mut w = BufWriter::new(f);
                walk(Path::new(&h), &mut w)?;
                w.flush()
            });
            if written.is_ok() {
                let _ = std::fs::rename(&part, &to);
            }
        }
        READING.store(false, SeqCst);
    });
}
/// A line that begins with `>` names a folder; those after it are what is in it.
fn walk(root: &Path, out: &mut impl Write) -> std::io::Result<()> {
    // Hidden and system.
    const SKIP: u32 = 0x2 | 0x4;
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        // Folders that say they only hold what can be made again, such as `target` of Rust.
        if dir.join("CACHEDIR.TAG").is_file() {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        writeln!(out, ">{}", dir.display())?;
        for e in entries.flatten() {
            let Ok(m) = e.metadata() else { continue };
            let name = e.file_name().to_string_lossy().into_owned();
            if m.file_attributes() & SKIP != 0 || name.starts_with('.') || junk(&name) || ["AppData", "node_modules", "Start Menu", "__pycache__"].contains(&name.as_str()) {
                continue;
            }
            // Links are not followed, they can go round in circles.
            if m.is_dir() {
                dirs.push(e.path());
            }
            writeln!(out, "{}{}\t{name}", if m.is_dir() { 'd' } else { 'f' }, m.last_write_time() / 10_000_000)?;
        }
    }
    Ok(())
}
/// How well a name answers: the whole of it, its beginning, the beginnings of its words, or somewhere inside.
fn rank(name: &str, query: &str, words: &[String]) -> u8 {
    let stem = name.rsplit_once('.').map_or(name, |n| n.0);
    if name == query || stem == query {
        0
    } else if name.starts_with(query) {
        1
    } else if words.iter().all(|w| name.match_indices(w.as_str()).any(|(i, _)| name[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric()))) {
        2
    } else {
        3
    }
}
fn pick(list: impl BufRead, query: &str, max: usize) -> Vec<Hit> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return vec![];
    }
    let query = words.join(" ");
    let (mut list, mut line, mut lower, mut dir) = (list, String::new(), String::new(), String::new());
    let mut found: Vec<((u8, Reverse<u64>), Hit)> = vec![];
    loop {
        line.clear();
        if !list.read_line(&mut line).is_ok_and(|n| n > 0) {
            break;
        }
        let l = line.trim_end();
        if let Some(d) = l.strip_prefix('>') {
            dir.clear();
            dir.push_str(d);
            continue;
        }
        let Some((head, name)) = l.split_once('\t') else { continue };
        lower.clear();
        lower.extend(name.chars().flat_map(char::to_lowercase));
        if !words.iter().all(|w| lower.contains(w)) {
            continue;
        }
        let key = (rank(&lower, &query, &words), Reverse(head.get(1..).and_then(|t| t.parse().ok()).unwrap_or(0)));
        if found.len() < max || found.last().is_some_and(|f| key < f.0) {
            let at = found.partition_point(|f| f.0 <= key);
            found.insert(at, (key, Hit { name: name.into(), path: format!("{dir}\\{name}"), folder: head.starts_with('d') }));
            found.truncate(max);
        }
    }
    found.into_iter().map(|f| f.1).collect()
}
/// The same question as `search`, answered from the file of names. Empty until there is one.
pub fn quick(query: &str, max: usize) -> Vec<Hit> {
    warm();
    std::fs::File::open(list_file()).map(|f| pick(BufReader::with_capacity(64 << 10, f), query, max)).unwrap_or_default()
}

/// The same everywhere else, for those who let Windows index more than their own folders. A disk it does not index has
/// nothing to say, and says so at once.
pub fn elsewhere(query: &str, max: usize) -> Vec<Hit> {
    let Some((home, names)) = home().zip(names(query)) else { return vec![] };
    let filter = format!("{names} AND NOT System.ItemPathDisplay:~<\"{home}\\\"");
    let mut out = vec![];
    for disk in crate::stats::fixed() {
        if out.len() < max {
            out.extend(find(&format!("{disk}:\\"), &filter, max - out.len()).unwrap_or_default());
        }
    }
    out
}

/// What programs keep for themselves, and shortcuts to apps, which are found as apps.
const OF_NO_USE: [&str; 2] = [r"\AppData\", r"\Start Menu\"];

fn home() -> Option<String> {
    std::env::var("USERPROFILE").ok().filter(|h| !h.is_empty())
}
/// The question to the index: every word somewhere in the name.
fn names(query: &str) -> Option<String> {
    let words: Vec<String> = query.split_whitespace().map(|w| w.replace(['"', '*', '(', ')', ':'], "")).filter(|w| !w.is_empty()).collect();
    (!words.is_empty()).then(|| words.iter().map(|w| format!("System.FileName:~=\"{w}\"")).collect::<Vec<_>>().join(" AND "))
}
fn find(dir: &str, filter: &str, max: usize) -> Result<Vec<Hit>> {
    let o = QueryOptions::new()?;
    o.SetFolderDepth(FolderDepth::Deep)?;
    o.SetIndexerOption(IndexerOption::OnlyUseIndexer)?;
    o.SetUserSearchFilter(&HSTRING::from(filter))?;
    let sort = o.SortOrder()?;
    sort.Clear()?;
    sort.Append(&SortEntry { PropertyName: h!("System.DateModified").clone(), AscendingOrder: false })?;
    let dir = StorageFolder::GetFolderFromPathAsync(&HSTRING::from(dir))?.join()?;
    let items = dir.CreateItemQueryWithOptions(&o)?.GetItemsAsync(0, max as u32)?.join()?;
    Ok(items
        .into_iter()
        .filter_map(|i| Some(Hit { name: i.Name().ok()?.to_string(), path: i.Path().ok()?.to_string(), folder: i.IsOfType(StorageItemTypes::Folder).unwrap_or(false) }))
        .filter(|h| !junk(&h.name) && !h.path.contains(r"\target\") && !h.path.is_empty() && !OF_NO_USE.iter().any(|p| h.path.contains(p)))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_path_is_a_path() {
        let t = |q: &str| typed_path(q);
        assert_eq!(t(r#" "C:\My files\a - b.mp4" "#).as_deref(), Some(r"C:\My files\a - b.mp4"));
        assert_eq!(t("d:/x y").as_deref(), Some(r"d:\x y"));
        assert_eq!(t(r"\\nas\films new").as_deref(), Some(r"\\nas\films new"));
        assert!(t(r"%windir%\system32").is_some_and(|p| p.to_lowercase().ends_with(r":\windows\system32")));
        for no in ["c:", "note: this", "https://a.b/c d", r"\\nas", "50% off", "a/b c"] {
            assert_eq!(t(no), None, "{no}");
        }
    }
    #[test]
    fn a_path_with_spaces_leads_to_its_file() {
        let dir = std::env::temp_dir().join(format!("smooth path {}", std::process::id()));
        std::fs::create_dir_all(dir.join("Sub folder")).unwrap();
        std::fs::write(dir.join("Green Meadow - promo.mp4"), "").unwrap();
        let names = |p: PathBuf| at(&p.to_string_lossy(), 8).into_iter().map(|h| h.name).collect::<Vec<_>>();
        assert_eq!(names(dir.join("Green Meadow - promo.mp4")), ["Green Meadow - promo.mp4"]);
        assert_eq!(names(dir.join("green mead")), ["Green Meadow - promo.mp4"]);
        assert_eq!(names(dir.clone())[1..], ["Sub folder", "Green Meadow - promo.mp4"]);
        assert!(names(dir.join("nothing here")).is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn the_name_itself_comes_first() {
        let list = ">C:\\a\nf30\t7fri4oz.bin\nf20\tmy 4oz take.wav\nf10\t4oz.wav\n>C:\\b\nf40\tnotes.txt\n";
        let found: Vec<_> = pick(list.as_bytes(), "4OZ", 8).into_iter().map(|h| h.path).collect();
        assert_eq!(found, ["C:\\a\\4oz.wav", "C:\\a\\my 4oz take.wav", "C:\\a\\7fri4oz.bin"]);
        assert!(junk("x4oz.o") && !junk("4oz.wav"));
    }
    #[test]
    fn drive_shortcut_matches_existing_drive() {
        let sys = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
        let hit = drive_or_folder(&sys.to_lowercase());
        assert!(hit.is_some_and(|(_, p)| p.eq_ignore_ascii_case(&format!("{sys}\\"))));
        assert!(drive_or_folder("notadrive").is_none());
    }
}
