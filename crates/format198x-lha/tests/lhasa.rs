//! Lhasa, an independent LHA reader, unpacks the same files from the same
//! archives. Run by `scripts/check-reference.py`; `LHA` names its command.

mod support;

use format198x_lha::Archive;
use std::process::Command;
use support::{member, samples};

#[test]
#[ignore = "needs Lhasa's lha command"]
fn lhasa_unpacks_the_same_files() {
    let lha = std::env::var("LHA").unwrap_or_else(|_| "lha".into());
    let folder = std::env::temp_dir().join(format!("format198x-lha-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a scratch folder");
    std::thread::scope(|scope| {
        for id in ["-lh0-", "-lh1-", "-lh4-", "-lh5-", "-lh6-", "-lh7-"] {
            let (lha, folder) = (&lha, &folder);
            scope.spawn(move || {
                for level in 0..=2 {
                    let mut archive = Vec::new();
                    for (name, data) in samples() {
                        archive.extend(member(level, id, &format!("in/{name}"), &data));
                    }
                    archive.push(0);
                    let mut ours = Vec::new();
                    for file in Archive::parse(&archive).expect("parses").members {
                        ours.extend(file.unpack(1 << 20).expect("unpacks"));
                    }
                    let path = folder.join(format!("{level}{id}.lzh"));
                    std::fs::write(&path, &archive).expect("writes");
                    let run = |command| {
                        let output = Command::new(lha).arg(command).arg(&path).output();
                        let output = output.expect("Lhasa runs");
                        assert!(output.status.success(), "{command} {id} level {level}");
                        output.stdout
                    };
                    run("t");
                    assert!(run("pq2") == ours, "{id} level {level}");
                    let list = String::from_utf8_lossy(&run("l")).into_owned();
                    for (name, _) in samples() {
                        assert!(list.contains(&format!("in/{name}")), "{list}");
                    }
                }
            });
        }
    });
    std::fs::remove_dir_all(&folder).expect("tidies up");
}
