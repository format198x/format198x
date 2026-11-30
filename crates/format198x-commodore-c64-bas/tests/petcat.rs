//! This crate against VICE's `petcat`, an independent BASIC V2 tokeniser and
//! lister, in both directions:
//!
//! - programs petcat tokenises must be byte-identical to this crate's, and
//!   must list here back to their source;
//! - programs this crate tokenises must list through petcat back to their
//!   source.
//!
//! The programs use every BASIC V2 keyword and the C64 cruncher's edge
//! cases. The one documented difference, `?`, is asserted rather than
//! avoided: the ROM stores it as the PRINT token, and so does this crate;
//! petcat stores the character.
//!
//! Ignored by default. Point `PETCAT` at petcat (or have it on `PATH`), or run
//! `scripts/check-reference.py --crate commodore-c64-bas`.

use std::path::{Path, PathBuf};
use std::process::Command;

use format198x_commodore_c64_bas::{list, tokenise};

/// Each program in the form the C64's LIST shows it.
const PROGRAMS: [&str; 3] = [
    // Every statement keyword.
    "10 REM ALL STATEMENTS
20 DIM A(10),B$(5):DEF FNX(Y)=Y*2:LET C=FNX(3)
30 FOR I=1 TO 10 STEP 2:NEXT I
40 INPUT \"NAME\";N$:INPUT#1,A$:GET K$
50 IF A>1 THEN GOSUB 100:ON A GOTO 10,20
60 READ D:DATA 1,2,THREE:RESTORE
70 PRINT#1,\"X\":PRINT TAB(5);SPC(2);\"Y\":CMD 4
80 OPEN 1,8,15:CLOSE 1:POKE 53280,0:WAIT 198,1:SYS 64738
90 LOAD \"F\",8:SAVE \"F\",8:VERIFY \"F\",8:LIST:CLR:CONT:NEW:RUN:STOP:END
100 GO TO 10:RETURN
",
    // Every function and operator.
    "10 A=SGN(-1)+INT(2.5)-ABS(-3)*USR(0)/FRE(0)^POS(0)
20 B=SQR(4)+RND(1)+LOG(2)+EXP(1)+COS(0)+SIN(0)+TAN(0)+ATN(1)
30 C=PEEK(1)+LEN(\"AB\")+VAL(\"3\")+ASC(\"A\")
40 D$=STR$(1)+CHR$(65)+LEFT$(\"AB\",1)+RIGHT$(\"AB\",1)+MID$(\"ABC\",2,1)
50 IF A>B AND B<C OR NOT A=C THEN END
",
    // The cruncher's edge cases: keywords without spaces, inside names, in
    // strings, after REM and DATA, and the line-number limits.
    "0 GOTO10
10 FORI=1TO10:SCORE=SCORE+I:NEXT
20 LET PRINTER=1
30 PRINT \"GOTO IS NOT A KEYWORD HERE\"
40 REM GOTO PRINT ?
50 DATA GOTO,PRINT:PRINT \"AFTER DATA\"
63999 END
",
];

fn petcat(args: &[&str]) {
    let tool = std::env::var("PETCAT").unwrap_or_else(|_| "petcat".to_owned());
    let output = Command::new(&tool).args(args).output().expect("run petcat");
    assert!(
        output.status.success(),
        "petcat {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(test: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "format198x-c64-bas-petcat-{}-{test}",
            std::process::id()
        ));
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

/// petcat takes unshifted (lower-case) source, as typed on a C64.
fn petcat_tokenise(scratch: &Scratch, source: &str) -> Vec<u8> {
    let input = scratch.path("in.txt");
    let output = scratch.path("theirs.prg");
    std::fs::write(&input, source.to_ascii_lowercase()).expect("source");
    petcat(&["-w2", "-o", text(&output), "--", text(&input)]);
    std::fs::read(&output).expect("petcat's PRG")
}

/// petcat's listing, in the upper-case form LIST shows, without its header.
fn petcat_list(scratch: &Scratch, prg: &[u8]) -> Vec<String> {
    let input = scratch.path("ours.prg");
    let output = scratch.path("listing.txt");
    std::fs::write(&input, prg).expect("PRG");
    petcat(&["-2", "-o", text(&output), "--", text(&input)]);
    std::fs::read_to_string(&output)
        .expect("petcat's listing")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with(';'))
        .map(str::to_ascii_uppercase)
        .collect()
}

fn lines(source: &str) -> Vec<String> {
    source.lines().map(str::to_owned).collect()
}

#[test]
#[ignore = "needs VICE's petcat; set PETCAT or put it on PATH"]
fn programs_petcat_tokenises_match_and_list_here() {
    let scratch = Scratch::new("programs_petcat_tokenises_match_and_list_here");
    for source in PROGRAMS {
        let theirs = petcat_tokenise(&scratch, source);
        let ours = tokenise(source).expect("tokenise").bytes;
        assert_eq!(
            theirs, ours,
            "petcat and this crate tokenise differently:\n{source}"
        );
        assert_eq!(list(&theirs).expect("list petcat's PRG"), lines(source));
    }
}

#[test]
#[ignore = "needs VICE's petcat; set PETCAT or put it on PATH"]
fn programs_this_crate_tokenises_list_through_petcat() {
    let scratch = Scratch::new("programs_this_crate_tokenises_list_through_petcat");
    for source in PROGRAMS {
        let ours = tokenise(source).expect("tokenise").bytes;
        assert_eq!(petcat_list(&scratch, &ours), lines(source), "{source}");
    }
}

#[test]
#[ignore = "needs VICE's petcat; set PETCAT or put it on PATH"]
fn question_mark_differs_from_petcat_as_documented() {
    let scratch = Scratch::new("question_mark_differs_from_petcat_as_documented");
    let ours = tokenise("10 ?A\n").expect("tokenise").bytes;
    let theirs = petcat_tokenise(&scratch, "10 ?A\n");
    // The line body is after the load address, link and line number.
    assert_eq!(&ours[6..8], &[0x99, b'A'], "the ROM's PRINT token");
    assert_eq!(&theirs[6..8], b"?A", "petcat's literal character");
    assert_eq!(ours.len(), theirs.len());
    assert_eq!(petcat_list(&scratch, &ours), ["10 PRINTA"]);
    assert_eq!(list(&theirs).expect("list"), ["10 ?A"]);
}
