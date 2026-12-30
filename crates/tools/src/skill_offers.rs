//! The skills as a set-up of an agent lists them: each name, when to use it, and its slash commands. `callpath` hands them
//! on to `host`, which writes a short file for each (detailed design 13, "Setting a repository up").

/// One served skill, without its text, which `get_skill` gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillOffer {
    /// Its name.
    pub name: &'static str,
    /// When to use it, which an agent matches on.
    pub description: &'static str,
    /// What it does, in the line a person reads.
    pub summary: &'static str,
    /// Its slash commands under another name than its own.
    pub commands: Vec<&'static str>,
}

/// Every served skill, in the order they are listed.
pub fn skill_offers() -> Vec<SkillOffer> {
    let commands = skills::commands();
    skills::NAMES
        .iter()
        .filter_map(|name| skills::find(name))
        .map(|skill| SkillOffer {
            name: skill.name,
            description: skill.description,
            summary: skill.summary,
            commands: commands
                .iter()
                .filter(|(_, of)| *of == skill.name)
                .map(|(command, _)| *command)
                .collect(),
        })
        .collect()
}
