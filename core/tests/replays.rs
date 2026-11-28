//! Real .WAgame files through the page's API (viewer.rs), on the WA install (WA_ROOT):
//! `replays` loads the newest env N (default 20) of User\Games and plays each up to env FRAMES
//! (default 3000) frames; `live_input` starts a live game from the newest WA-named replay (env
//! FILE: another one) and checks that a held key changes the picture (WA's window procedure
//! gets it).

use wacore::viewer::*;

fn msg() -> String {
    unsafe { String::from_utf8_lossy(std::slice::from_raw_parts(v_msg_ptr(), v_msg_len())).to_string() }
}

fn newest(n: usize) -> Vec<std::path::PathBuf> {
    let dir = format!(r"{}\User\Games", wacore::files::root());
    let Ok(rd) = std::fs::read_dir(&dir) else { return Vec::new() };
    let mut v: Vec<_> = rd.filter_map(|e| e.ok()).map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("wagame"))).collect();
    v.sort();
    v.reverse();
    v.truncate(n);
    v
}

fn picture() -> Vec<u8> {
    let p = v_picture();
    if p.is_null() {
        return Vec::new();
    }
    unsafe { std::slice::from_raw_parts(p, (v_width() * v_height() * 4) as usize).to_vec() }
}

#[test]
fn replays() {
    let n = std::env::var("N").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
    let frames: u32 = std::env::var("FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(3000);
    let (mut ok, mut failed) = (0, Vec::new());
    for p in newest(n) {
        let name: String = p.file_name().unwrap().to_string_lossy().chars().take(48).collect();
        wacore::files::add("<replay>", std::fs::read(&p).unwrap());
        v_live(0);
        let rc = v_load(1920, 1080);
        let res = if rc != 0 {
            Err(format!("load: {}", msg()))
        } else {
            let mut r = Ok(());
            for _ in 0..frames {
                match v_tick(1, 0) {
                    0 => {}
                    1 => break,
                    _ => {
                        r = Err(msg());
                        break;
                    }
                }
            }
            r
        };
        match res {
            Ok(()) => {
                ok += 1;
                println!("{name}: ok (frame {} of {})", v_frame(), v_frames());
            }
            Err(e) => {
                println!("{name}: {e}");
                failed.push(name);
            }
        }
    }
    println!("{ok} ok, {} failed", failed.len());
}

#[test]
fn live_input() {
    // env FILE: a replay of User\Games (default the newest)
    let p = match std::env::var("FILE") {
        Ok(f) => std::path::Path::new(&format!(r"{}\User\Games", wacore::files::root())).join(f),
        // the newest game WA named itself ("[Offline]" / "[Online]"): custom schemes such as
        // rope races may not let a worm walk at once
        Err(_) => match newest(usize::MAX).into_iter().find(|p| p.to_string_lossy().contains("line]")) {
            Some(p) => p,
            None => return,
        },
    };
    let run = |key: bool| -> Vec<u8> {
        wacore::files::add("<replay>", std::fs::read(&p).unwrap());
        v_live(1);
        assert_eq!(v_load(1920, 1080), 0, "{}", msg());
        for k in 0..350 {
            if key && k == 150 {
                // → held: the turn starts and the worm walks
                assert_eq!(v_key(0x27, 1), 0, "{}", msg());
            }
            assert_eq!(v_tick(1, (k == 349) as u32), 0, "{}", msg());
        }
        picture()
    };
    let (still, walked) = (run(false), run(true));
    assert!(!still.is_empty() && still != walked, "a held key changed nothing");
}
