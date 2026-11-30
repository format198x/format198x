//! This crate's lister against programs another tokeniser stores: zmakebas
//! tokenises the ROM LIST cases (tests/fixtures/rom-list) and a `DEF FN`
//! program, and this crate must list its bytes as Fuse's `listbasic`
//! (libspectrum) lists them.
//!
//! zmakebas drops the spaces typed between tokens, which the ROM's editor
//! keeps, so its bytes are not compared with this crate's tokeniser; both
//! listers read the same bytes instead. Leading and trailing spaces are not
//! compared: `listbasic` right-aligns line numbers in five columns, the ROM
//! in four.
//!
//! Ignored by default. Set `ZMAKEBAS` and `LISTBASIC` (or put both on
//! `PATH`), or run `scripts/check-reference.py --crate
//! sinclair-zx-spectrum-bas`.

use std::path::{Path, PathBuf};
use std::process::Command;

use format198x_sinclair_zx_spectrum_bas::list;

/// Parameters, hidden numbers in a `DEF FN`, and the function called.
const DEF_FN: &str =
    "10 DEF FN a(x,y)=x*y+1.5\n20 DEF FN b$(s$)=s$+\"!\"\n30 PRINT FN a(2,3);FN b$(\"hi\")\n";

fn run(variable: &str, default: &str, args: &[&str]) -> String {
    let tool = std::env::var(variable).unwrap_or_else(|_| default.to_owned());
    let output = Command::new(&tool)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("run {tool}: {e}"));
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        output.status.success(),
        "{tool} {args:?} failed:\n{text}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    text
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let dir =
            std::env::temp_dir().join(format!("format198x-bas-zmakebas-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("scratch directory");
        Scratch(dir)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn text(path: &Path) -> &str {
    path.to_str().expect("UTF-8 scratch path")
}

/// The data of a tape's second block, the program after its header: the
/// block's flag and checksum stripped.
fn program_block(tape: &[u8]) -> &[u8] {
    let first = usize::from(u16::from_le_bytes([tape[0], tape[1]]));
    let at = 2 + first;
    let second = usize::from(u16::from_le_bytes([tape[at], tape[at + 1]]));
    &tape[at + 3..at + 2 + second - 1]
}

fn trimmed<S: AsRef<str>>(lines: &[S]) -> Vec<String> {
    lines
        .iter()
        .map(|line| line.as_ref().trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect()
}

#[test]
#[ignore = "needs zmakebas and Fuse's listbasic; set ZMAKEBAS and LISTBASIC or put them on PATH"]
fn this_crate_lists_zmakebas_programs_as_listbasic_does() {
    let scratch = Scratch::new();
    for (name, source) in [
        ("cases", include_str!("fixtures/rom-list/cases.bas")),
        ("deffn", DEF_FN),
    ] {
        let bas = scratch.path(&format!("{name}.bas"));
        let tap = scratch.path(&format!("{name}.tap"));
        std::fs::write(&bas, source).expect("source");
        run("ZMAKEBAS", "zmakebas", &["-o", text(&tap), text(&bas)]);
        let theirs = trimmed(
            &run("LISTBASIC", "listbasic", &[text(&tap)])
                .lines()
                .collect::<Vec<_>>(),
        );

        let tape = std::fs::read(&tap).expect("zmakebas's tape");
        let ours = trimmed(&list(program_block(&tape)).expect("list"));
        assert_eq!(ours.len(), source.lines().count(), "{name}: lines listed");
        assert_eq!(ours, theirs, "{name}");
    }
}
