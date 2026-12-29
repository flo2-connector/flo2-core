//! `--merge-driver BASE OURS THEIRS [PATH]`: git's merge driver for a design's export (interface 11, section 6a; asked for
//! from use as F-003). Git hands over three files of its own and reads the result back out of the second. It joins two
//! people's exports record by record, where git would join them line by line. No design is opened.
//!
//! Git's contract: 0 says the result is in OURS; anything else leaves the path unmerged for a person. So OURS is written
//! only when nothing is left to ask, whole, and otherwise stays as it was. Git deletes its three files afterwards, so what
//! is printed to finish by hand takes the same three from git's index, where they stay until the path is added.

use std::path::Path;

use crate::below::Below;
use crate::shell::Ending;

/// The files, as git names them, and the answers of `--decide`.
#[derive(Debug, Clone, Copy)]
pub struct Merging<'a> {
    /// `BASE OURS THEIRS`, and where the file is in the project when git said it (`%P`).
    pub files: &'a [String],
    /// `ID=SIDE`, each.
    pub decided: &'a [String],
}

/// Join the three files, write the result over the second, and say on the error stream what was done.
pub fn run<B: Below>(below: &B, merging: Merging<'_>) -> Ending {
    let mut lines = Vec::new();
    let joined = join(below, merging, &mut lines);
    for line in &lines {
        eprintln!("{}: {line}", "flo2-core");
    }
    match joined {
        Ok(ending) => ending,
        Err(why) => {
            eprintln!("Error: {why}. Nothing was written, and the file is left unmerged.");
            Ending::Refused
        }
    }
}

fn join<B: Below>(
    below: &B,
    merging: Merging<'_>,
    lines: &mut Vec<String>,
) -> Result<Ending, String> {
    let [base, ours, theirs, rest @ ..] = merging.files else {
        return Err("--merge-driver takes BASE OURS THEIRS".to_string());
    };
    let read = |path: &String| {
        std::fs::read_to_string(path).map_err(|e| format!("{path} could not be read: {e}"))
    };
    let decided = merging
        .decided
        .iter()
        .map(|said| {
            said.rsplit_once('=')
                .map(|(id, side)| (id.trim().to_string(), side.trim().to_string()))
                .ok_or_else(|| format!("--decide {said:?} is not ID=base, ID=ours or ID=theirs"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let joined = below.join_exports([&read(base)?, &read(ours)?, &read(theirs)?], &decided)?;
    lines.extend(joined.notes);
    let Some(text) = joined.text else {
        let path = rest.first().map_or("<the export>", String::as_str);
        lines.push(how_to_finish(path, &joined.conflicts, merging.decided));
        return Ok(Ending::Refused);
    };
    std::fs::write(Path::new(ours), text)
        .map_err(|e| format!("{ours} could not be written: {e}"))?;
    lines.push(format!(
        "the two exports are joined, {} change(s) taken from the one side that made them",
        joined.taken
    ));
    Ok(Ending::Reply)
}

/// The conflicts, and the commands that settle them.
fn how_to_finish(path: &str, conflicts: &[(String, String)], decided: &[String]) -> String {
    let mut said = format!(
        "{} thing(s) in {path} were changed on both sides, and a person has to choose. The file is as it was on our \
         side; nothing of the other side is lost.\n",
        conflicts.len()
    );
    for (id, question) in conflicts {
        said.push_str(&format!("\n  {id}\n    {question}\n"));
    }
    let quoted = |text: &str| format!("'{}'", text.replace('\'', r"'\''"));
    let stage = |n: u8| quoted(&format!(":{n}:{path}"));
    let answers: String = decided
        .iter()
        .map(|d| format!(" --decide {}", quoted(d)))
        .chain(
            conflicts
                .iter()
                .map(|(id, _)| format!(" \\\n    --decide {id}=ours")),
        )
        .collect();
    said.push_str(&format!(
        "\nTo finish, from the top of the repository, with each `ours` below changed to `theirs` or `base` where that is \
         right:\n\n  d=$(mktemp -d)\n  git show {} > $d/base || : > $d/base\n  git show {} > $d/ours\n  git show {} > $d/theirs\n  \
         flo2-core --merge-driver $d/base $d/ours $d/theirs{answers} \\\n    && cp $d/ours {path} && git add {path}\n",
        stage(1),
        stage(2),
        stage(3),
        path = quoted(path),
    ));
    said
}
