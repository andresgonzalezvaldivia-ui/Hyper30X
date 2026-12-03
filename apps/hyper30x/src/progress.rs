//! The preparation's progress, in lines of its output the launcher reads
//! back (Big Picture's terminal shows them as a bar): `progreso: shaders
//! 12000`, `progreso: pipelines 340 de 900`, `progreso: listo`.

/// How far a preparation is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Translating the shaders: this many so far (how many there are is
    /// not known until the end).
    Shaders { done: usize },
    /// Making the pipelines used before: `done` of `of`.
    Pipelines { done: usize, of: usize },
    /// Ready.
    Done,
}

/// What every progress line starts with.
const PREFIX: &str = "progreso: ";

/// The line that says `step`.
pub fn line(step: Step) -> String {
    match step {
        Step::Shaders { done } => format!("{PREFIX}shaders {done}"),
        Step::Pipelines { done, of } => format!("{PREFIX}pipelines {done} de {of}"),
        Step::Done => format!("{PREFIX}listo"),
    }
}

/// The step a line of the output says, if it is one of [`line`]'s (spaces
/// and a `\r` at its end left out).
pub fn parse(text: &str) -> Option<Step> {
    let words: Vec<&str> = text.trim_end().strip_prefix(PREFIX)?.split(' ').collect();
    match words.as_slice() {
        ["shaders", done] => Some(Step::Shaders {
            done: done.parse().ok()?,
        }),
        ["pipelines", done, "de", of] => Some(Step::Pipelines {
            done: done.parse().ok()?,
            of: of.parse().ok()?,
        }),
        ["listo"] => Some(Step::Done),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_lines_read_back() {
        for step in [
            Step::Shaders { done: 12_000 },
            Step::Pipelines { done: 340, of: 900 },
            Step::Done,
        ] {
            assert_eq!(parse(&line(step)), Some(step));
        }
        assert_eq!(
            parse("progreso: pipelines 340 de 900\r"),
            Some(Step::Pipelines { done: 340, of: 900 })
        );
    }

    #[test]
    fn other_lines_are_not_progress() {
        assert_eq!(parse("Hyper30X: paso 1 de 2: traduciendo"), None);
        assert_eq!(parse("progreso: pipelines muchos"), None);
        assert_eq!(parse(""), None);
    }
}
