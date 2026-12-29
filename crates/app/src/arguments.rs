//! The command line.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demo {
    Window,
    Panel,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Arguments {
    /// Made-up devices, and nothing is read or written.
    pub demo: Option<Demo>,
    /// Only the icon near the clock: at the start of Windows.
    pub is_quiet: bool,
    pub version: bool,
    pub french: Option<bool>,
    /// The id of an end of the cable, and its new name. Only for the start as administrator.
    pub name_cable: Option<(String, String)>,
}

impl Arguments {
    /// What is unknown is ignored.
    pub fn read(line: &[String]) -> Self {
        let mut arguments = Self::default();
        let mut words = line.iter().map(String::as_str);
        while let Some(word) = words.next() {
            match word {
                "--demo" => arguments.demo = Some(Demo::Window),
                "--demo=panel" => arguments.demo = Some(Demo::Panel),
                "--tray" => arguments.is_quiet = true,
                "--version" => arguments.version = true,
                "--lang=fr" => arguments.french = Some(true),
                "--lang=en" => arguments.french = Some(false),
                "--name-cable" => {
                    if let (Some(id), Some(name)) = (words.next(), words.next()) {
                        arguments.name_cable = Some((id.to_owned(), name.to_owned()));
                    }
                }
                _ => {}
            }
        }
        arguments
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_words_are_ignored() {
        let read = |line: &str| Arguments::read(&line.split(' ').map(str::to_owned).collect::<Vec<_>>());
        assert_eq!(read("--theme dark --what"), Arguments::default());
        assert_eq!(read("--name-cable a"), Arguments::default());
        assert_eq!(read("--name-cable a b").name_cable, Some(("a".into(), "b".into())));
        assert_eq!(read("--demo=panel --lang=en").demo, Some(Demo::Panel));
        assert!(read("--tray").is_quiet);
    }
}
