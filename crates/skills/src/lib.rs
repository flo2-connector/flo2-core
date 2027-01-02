//! `skills`: The skill texts and the opening instructions, as data: the twenty kept from reflow2 and flo2-core's own.
//!
//! See `docs/modules.md` and `docs/detailed-design/10-skills.md` for what this module does and may use: it uses no
//! other module. The texts are files beside the code (`texts/skills/<name>/SKILL.md`, `texts/AGENTS.md`,
//! `texts/POINTER.md`), each reflow2 0.105.0's text with the changes `docs/skill-text-changes.md` sets out, apart from
//! those of `OWN`, and a test holds them to that document (`tests/the_documented_changes.rs`). `build.rs` embeds them when the program
//! is built and refuses to build when one names a tool that is not listed (choice S2).
//!
//! Drawn from reflow2 0.105.0's `skills.rs`: a skill found by its name, its slash command or its other name; the
//! opening instructions whole or by section; the pointer a project holds. Nothing here is served yet: `get_skill`
//! and `get_instructions` come in step 3 of build 6.

#[cfg(test)]
mod check;
mod variants;

use std::borrow::Cow;

/// The skills' names, in a fixed order (interface 16: "the names of the skills"): the fourteen of 2026-12-05, the two
/// the owner kept on 2026-12-18, the four on arguments and proofs, prepared on 2026-12-25, then flo2-core's own.
pub const NAMES: [&str; 22] = [
    "adopt",
    "brainstorm",
    "capture-intent",
    "capture-session",
    "detect-and-ask",
    "genesis",
    "hub",
    "jot",
    "link-artifacts",
    "optimize",
    "plan-increments",
    "revise-design",
    "root-cause",
    "where-am-i",
    "where-does-it-go",
    "build-gate",
    "design-an-argument",
    "design-a-proof",
    "design-a-phenomenon",
    "work-a-proof-hole",
    "bring-in-a-sysml-model",
    "show-a-design-to-a-reader",
];

/// The skills written for flo2-core, which reflow2 never had: no text of reflow2's stands behind them.
pub const OWN: [&str; 2] = ["bring-in-a-sysml-model", "show-a-design-to-a-reader"];

/// One skill, embedded from `texts/skills/<name>/SKILL.md` when the program is built.
#[derive(Debug)]
pub struct Skill {
    /// Its folder's name and its frontmatter's `name`, the same (the build holds them equal).
    pub name: &'static str,
    /// The frontmatter's `description`: when to use it, which an agent matches on.
    pub description: &'static str,
    /// The line a person reads (`metadata.summary`).
    pub summary: &'static str,
    /// Who it is for: anyone, operator or agent (`metadata.audience`).
    pub audience: &'static str,
    /// When to reach for it, in at most eight words (`metadata.use_when`).
    pub use_when: &'static str,
    /// The whole text, frontmatter and marked lines included.
    pub body: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/texts.rs"));

/// Where the program runs, which chooses the version of a marked line (reflow2's `Served`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Served {
    /// On a person's own machine.
    Local,
    /// For others, behind flo2.io.
    Hosted,
}

impl Skill {
    /// The text as it reads where it is `served`: each marked block's lines for that side, the markers gone. A text
    /// with no marked block is its source, byte for byte.
    pub fn served_body(&self, served: Served) -> Cow<'static, str> {
        if variants::has_variants(self.body) {
            Cow::Owned(variants::render(self.body, served == Served::Hosted))
        } else {
            Cow::Borrowed(self.body)
        }
    }
}

/// The other names a skill answers to, and the commands that are no skill (reflow2's `COMMAND_ALIASES`, for the
/// skills kept). reflow2 serves onboarding and ci-gate under those names; here they are where-does-it-go and
/// build-gate, and reflow2's names are their other names (the owner's words of 2026-12-18). `reader` is flo2-core's.
const OTHER_NAMES: &[(&str, Result<&str, &str>)] = &[
    ("req", Ok("capture-intent")),
    ("gaps", Ok("detect-and-ask")),
    ("where", Ok("where-am-i")),
    (
        "decisions",
        Err("no skill — it calls `scan_nodes` for the `Decision` type directly"),
    ),
    (
        "debt",
        Err("no skill — it calls the `loop_status` tool directly"),
    ),
    (
        "next",
        Err("no skill — it calls the `what_next` tool directly"),
    ),
    ("note", Ok("jot")),
    ("log-issue", Ok("jot")),
    ("onboarding", Ok("where-does-it-go")),
    ("ci-gate", Ok("build-gate")),
    ("reader", Ok("show-a-design-to-a-reader")),
];

/// The skill a name means: its own name, its slash command or its other name, each with or without a leading
/// slash, so "gaps", "/gaps", "detect-and-ask" and "/detect-and-ask" all mean detect-and-ask (reflow2's `resolve`).
pub fn find(name: &str) -> Option<&'static Skill> {
    let bare = name.trim().trim_start_matches('/');
    let own = |n: &str| SKILLS.iter().find(|s| s.name == n);
    own(bare).or_else(|| {
        OTHER_NAMES
            .iter()
            .find(|(other, _)| *other == bare)
            .and_then(|(_, target)| target.ok())
            .and_then(own)
    })
}

/// The sentence that turns a refusal into an instruction, when the name asked for is a slash command or another
/// name rather than a skill's own (reflow2's `alias_hint`, in its words).
pub fn alias_hint(name: &str) -> Option<String> {
    OTHER_NAMES
        .iter()
        .find(|(other, _)| *other == name)
        .map(|(other, target)| match target {
            Ok(skill) => format!("'{other}' is the slash command; it is served as '{skill}'."),
            Err(why) => format!("'{other}' is a slash command with {why}."),
        })
}

/// The slash commands that mean a skill under another name, each with that skill's own name.
pub fn commands() -> Vec<(&'static str, &'static str)> {
    OTHER_NAMES
        .iter()
        .filter_map(|(command, target)| target.ok().map(|skill| (*command, skill)))
        .collect()
}

/// The opening instructions, whole (`texts/AGENTS.md`).
pub const INSTRUCTIONS: &str = include_str!("../texts/AGENTS.md");

/// The short file a project with no instruction file is given (`texts/POINTER.md`).
pub const POINTER: &str = include_str!("../texts/POINTER.md");

/// One `##` section of the opening instructions, or the pointer, asked for on its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// Made from the heading, as a caller passes it: `the-loop`.
    pub slug: String,
    /// The heading as written, without the `##`.
    pub title: String,
    /// The section's text, heading included.
    pub body: String,
}

/// The opening instructions split at their `##` headings, in order. What stands before the first is the section
/// `overview`, so the sections joined are the instructions (reflow2's `instruction_sections`).
pub fn sections() -> Vec<Section> {
    let mut out = Vec::new();
    let mut title = String::from("overview");
    let mut body = String::new();
    for line in INSTRUCTIONS.lines() {
        if let Some(rest) = line.strip_prefix("## ") {
            if !body.trim().is_empty() {
                out.push(Section {
                    slug: slug(&title),
                    title: title.clone(),
                    body: body.clone(),
                });
            }
            title = rest.trim().to_string();
            body.clear();
        }
        body.push_str(line);
        body.push('\n');
    }
    if !body.trim().is_empty() {
        out.push(Section {
            slug: slug(&title),
            title,
            body,
        });
    }
    out
}

/// The pointer, served as a section of its own beside the instructions and never inside them (reflow2's
/// `pointer_section`; detailed design 10, choice S3). reflow2's terminal section is not carried.
pub fn pointer_section() -> Section {
    Section {
        slug: "pointer".to_string(),
        title: "The pointer file a project holds (AGENTS.md, or REFLOW2.md beside an existing one)"
            .to_string(),
        body: POINTER.to_string(),
    }
}

/// A heading as a slug a person can type: lower case letters and digits, one dash between words, and an
/// apostrophe dropped, so `reader's` is `readers` (reflow2's `slugify`).
fn slug(heading: &str) -> String {
    let mut out = String::new();
    let mut last_dash = true;
    for ch in heading.chars() {
        if ch == '\'' || ch == '\u{2019}' {
            continue;
        }
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_are_each_given_once_in_the_documents_order() {
        let mut once = NAMES.to_vec();
        once.sort_unstable();
        once.dedup();
        assert_eq!(once.len(), 22);
        // The fourteen of 2026-12-05 in the order of their names, the two of 2026-12-18, the four of 2026-12-25, then
        // flo2-core's own.
        let mut fourteen = NAMES[..14].to_vec();
        fourteen.sort_unstable();
        assert_eq!(fourteen, NAMES[..14].to_vec());
        assert_eq!(NAMES[14..16], ["where-does-it-go", "build-gate"]);
        assert_eq!(
            NAMES[16..20],
            [
                "design-an-argument",
                "design-a-proof",
                "design-a-phenomenon",
                "work-a-proof-hole"
            ]
        );
        assert_eq!(NAMES[20..], OWN);
    }

    /// Each command finds the skill it is listed with, and one that is no skill is not listed.
    #[test]
    fn the_commands_are_the_other_names_that_mean_a_skill() {
        let listed = commands();
        assert!(listed.contains(&("req", "capture-intent")) && listed.len() == 8);
        for (command, skill) in listed {
            assert_eq!(find(command).map(|s| s.name), Some(skill));
            assert!(!NAMES.contains(&command));
        }
    }

    #[test]
    fn the_embedded_texts_are_the_named_ones() {
        let mut embedded: Vec<&str> = SKILLS.iter().map(|s| s.name).collect();
        let mut names = NAMES.to_vec();
        embedded.sort_unstable();
        names.sort_unstable();
        assert_eq!(embedded, names);
    }

    #[test]
    fn every_name_resolves_by_its_name_and_slash_command_and_unknown_names_do_not() {
        for name in NAMES {
            for asked in [name.to_string(), format!("/{name}"), format!("  {name} ")] {
                assert_eq!(find(&asked).map(|s| s.name), Some(name), "{asked:?}");
            }
        }
        for asked in [
            "",
            "/",
            "frobnicate",
            "impact-check",
            "check-health",
            "Adopt",
            "adopt-x",
        ] {
            assert!(find(asked).is_none(), "{asked:?}");
        }
    }

    #[test]
    fn every_other_name_resolves_to_its_skill() {
        for (other, skill) in [
            ("req", "capture-intent"),
            ("gaps", "detect-and-ask"),
            ("where", "where-am-i"),
            ("note", "jot"),
            ("log-issue", "jot"),
            ("onboarding", "where-does-it-go"),
            ("ci-gate", "build-gate"),
            ("reader", "show-a-design-to-a-reader"),
        ] {
            assert_eq!(find(other).map(|s| s.name), Some(skill), "{other}");
            assert_eq!(
                find(&format!("/{other}")).map(|s| s.name),
                Some(skill),
                "/{other}"
            );
        }
        for (other, target) in OTHER_NAMES {
            assert!(
                !NAMES.contains(other),
                "{other} is a skill's own name, not another name"
            );
            if let Ok(skill) = target {
                assert!(
                    NAMES.contains(skill),
                    "{other} names {skill}, which is not kept"
                );
            }
        }
    }

    #[test]
    fn a_command_that_is_no_skill_resolves_to_nothing_and_its_hint_names_the_tool() {
        for (command, tool) in [
            ("debt", "`loop_status`"),
            ("decisions", "`scan_nodes`"),
            ("next", "`what_next`"),
        ] {
            assert!(find(command).is_none(), "{command}");
            let hint = alias_hint(command).expect("a known command");
            assert!(hint.contains(tool), "{hint}");
        }
        assert_eq!(
            alias_hint("onboarding").as_deref(),
            Some("'onboarding' is the slash command; it is served as 'where-does-it-go'.")
        );
        assert!(alias_hint("frobnicate").is_none());
    }

    #[test]
    fn each_text_reads_the_side_of_a_marked_line_where_it_is_served() {
        for skill in SKILLS {
            let (local, hosted) = (
                skill.served_body(Served::Local),
                skill.served_body(Served::Hosted),
            );
            if skill.name == "build-gate" {
                // The one text with a marked block, from reflow2's ci-gate: how the committed export is made.
                assert!(variants::has_variants(skill.body));
                assert_ne!(local, hosted);
                for side in [&local, &hosted] {
                    assert!(!side.contains("<!-- reflow2:"), "a marker is served");
                    assert!(side.contains("1. **Make the committed export real.**"));
                }
            } else {
                assert!(
                    !variants::has_variants(skill.body),
                    "{} holds a marked line",
                    skill.name
                );
                assert_eq!(local, skill.body);
                assert_eq!(hosted, skill.body);
            }
        }
        let marked = Skill {
            name: "x",
            description: "x",
            summary: "x",
            audience: "agent",
            use_when: "x",
            body: "a\n<!-- reflow2:local -->\nhere\n<!-- reflow2:hosted -->\nthere\n<!-- reflow2:end -->\n",
        };
        assert_eq!(marked.served_body(Served::Local), "a\nhere\n");
        assert_eq!(marked.served_body(Served::Hosted), "a\nthere\n");
    }

    #[test]
    fn the_sections_rejoin_into_the_instructions_and_each_has_its_own_slug() {
        let all = sections();
        assert_eq!(all.first().map(|s| s.slug.as_str()), Some("overview"));
        let joined: String = all.iter().map(|s| s.body.as_str()).collect();
        assert_eq!(joined, INSTRUCTIONS);
        let mut slugs: Vec<&str> = all.iter().map(|s| s.slug.as_str()).collect();
        let count = slugs.len();
        slugs.sort_unstable();
        slugs.dedup();
        assert_eq!(slugs.len(), count, "a slug given twice");
        assert!(
            !slugs.contains(&"pointer"),
            "the pointer is beside the sections, never one of them"
        );
        assert_eq!(pointer_section().body, POINTER);
        assert_eq!(
            slug("If reflow2 gets in your way, say so"),
            "if-reflow2-gets-in-your-way-say-so"
        );
        assert_eq!(slug("The reader's lens"), "the-readers-lens");
    }
}
