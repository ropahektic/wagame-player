//! The product check: WA's own main loop (headful, every game function transliterated) plays
//! a golden replay, and after each game frame its lockstep state must equal the recording's
//! stage F of that frame (after message 2). Needs the recordings (env GOLD_DIR, default the
//! folder `golden`: each .WAgame beside its .wagold) and the WA install (WA_ROOT).
//! env ONLY (a name part), LIMIT (last frame), MAXSECS (per replay, default 50).

use flate2::read::GzDecoder;
use std::io::{BufRead, BufReader};
use wacore::wa::maps::{land_for, MapIn};
use wacore::wa::load::{exe_path, Loader};
use wacore::wa::Wa;
use wacore::wagame::WaGame;

mod common;

use common::gold::Gold;

fn gold_dir() -> String {
    std::env::var("GOLD_DIR").unwrap_or_else(|_| "golden".into())
}

#[test]
fn lockstep() {
    let exe = std::fs::read(exe_path()).unwrap();
    let only = std::env::var("ONLY").ok();
    let limit: i32 = std::env::var("LIMIT").ok().and_then(|v| v.parse().ok()).unwrap_or(i32::MAX);
    let maxs: u64 = std::env::var("MAXSECS").ok().and_then(|v| v.parse().ok()).unwrap_or(50);
    let Ok(dir) = std::fs::read_dir(gold_dir()) else { return };
    let mut files: Vec<_> = dir.filter_map(|e| e.ok()).map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("wagame")) && p.with_extension("wagold").exists()).collect();
    files.sort();
    if only.is_none() {
        files.truncate(1);
    }
    let mut failed = 0;
    for p in files {
        let name: String = p.file_name().unwrap().to_string_lossy().chars().take(24).collect();
        if only.as_ref().is_some_and(|o| !name.contains(o.as_str())) {
            continue;
        }
        let t0 = std::time::Instant::now();
        let file = std::fs::read(&p).unwrap();
        let g = WaGame::parse(&file).unwrap();
        let mut l = Loader::new(&exe).unwrap();
        l.load_replay(&g).unwrap();
        let ld = land_for(&mut l, &g).expect("map");
        let mut wa = Wa::start(l, MapIn::Generated(&ld), &file, 1920, 1080).unwrap();
        let gf = std::fs::File::open(p.with_extension("wagold")).unwrap();
        let mut lines = BufReader::new(GzDecoder::new(gf)).lines().map_while(Result::ok);
        let mut rec = Gold::default();
        let (mut last, mut checked, mut stop) = (-1i32, 0u32, String::new());
        while let Some(st) = rec.next_stage(&mut lines) {
            if st != 'F' {
                continue;
            }
            if rec.frame > limit || t0.elapsed().as_secs() > maxs {
                break;
            }
            // WA's loop to the end of that frame (the counter is one on after message 2)
            let want = rec.frame as u32 + 1;
            while wa.m.r32(wa.world + 0x5CC) < want && stop.is_empty() {
                wa.gen_bt.clear();
                if let Err(e) = wa.tick(20, std::env::var("NODRAW").is_err()) {
                    stop = format!("frame {}: {e:x?} via {:x?}", wa.m.r32(wa.world + 0x5CC), wa.gen_bt);
                }
            }
            if !stop.is_empty() {
                break;
            }
            if wa.m.r32(wa.world + 0x5CC) != want {
                stop = format!("frame {}: WA's loop went past it", rec.frame);
                break;
            }
            // the end of frame (0x531D00) after stage F: the counter on, the in-frame flag off
            let mut cmp = wa.clone();
            cmp.m.w32(cmp.world + 0x5CC, want - 1);
            cmp.m.w32(cmp.world + 0x5D0, 1);
            let d = common::compare_lockstep_at(&cmp, &rec, true);
            if !d.is_empty() {
                stop = format!("frame {}: {} differences, first {}", rec.frame, d.len(), d.iter().take(40).map(|x| x.1.clone()).collect::<Vec<_>>().join("; "));
                break;
            }
            last = rec.frame;
            checked += 1;
        }
        if !stop.is_empty() {
            failed += 1;
        }
        println!("{name}: {checked} frames exact, through {last} ({:.1}s); {}", t0.elapsed().as_secs_f64(), if stop.is_empty() { "ok".to_string() } else { stop });
    }
    assert_eq!(failed, 0, "a replay left WA's recorded state");
}
