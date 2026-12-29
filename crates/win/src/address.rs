/// The address as it is given to the system, or `None` when it is neither a web page nor a letter to write: the shell would
/// run anything else.
pub(crate) fn of_web(url: &str) -> Option<String> {
    let url = url.trim();
    if let Some(letter) = url.get(..7).filter(|scheme| scheme.eq_ignore_ascii_case("mailto:")) {
        // Some mail programs would add a file of this computer.
        let (rest, whom) = (&url[letter.len()..], url[letter.len()..].split('?').next()?);
        let is_safe = whom.contains('@') && !rest.to_ascii_lowercase().contains("attach") && !rest.starts_with('-');
        return is_safe.then(|| encoded("mailto:", rest))?;
    }
    let (scheme, rest) = url.split_once("://")?;
    let scheme = ["https", "http"]
        .into_iter()
        .find(|known| scheme.eq_ignore_ascii_case(known))?;
    if !rest.starts_with(char::is_alphanumeric) {
        return None;
    }
    encoded(&format!("{scheme}://"), rest)
}

fn encoded(scheme: &str, rest: &str) -> Option<String> {
    let mut address = scheme.to_owned();
    for character in rest.chars() {
        if character.is_ascii_graphic() && !matches!(character, '"' | '<' | '>' | '\\') {
            address.push(character);
        } else if character.is_control() {
            return None;
        } else {
            // A browser does the same with what is typed.
            for byte in character.encode_utf8(&mut [0; 4]).bytes() {
                address.push_str(&format!("%{byte:02X}"));
            }
        }
    }
    Some(address)
}

#[cfg(test)]
mod tests {
    use super::of_web;

    #[test]
    fn only_web_pages_open() {
        for url in [
            "",
            "https://",
            "http:///etc/passwd",
            "file:///C:/Windows/System32/calc.exe",
            "C:\\Windows\\System32\\calc.exe",
            "calc.exe",
            "javascript:alert(1)",
            "ms-settings:display",
            "https://a.example/\r\nb",
            "https://-a",
            "mailto:",
            "mailto:ada",
            "mailto:-x@a.example",
            "mailto:ada@a.example?attach=C:\\a.txt",
            "mailto:ada@a.example?ATTACHMENT=//b/c",
            "mailto:ada@a.example\r\nb",
        ] {
            assert_eq!(of_web(url), None, "{url}");
        }
    }

    #[test]
    fn other_characters_are_written_as_a_browser_does() {
        let same = "https://a.example/b?c=d&e=%20#f";
        assert_eq!(of_web(same).as_deref(), Some(same));
        assert_eq!(
            of_web("MailTo:ada@a.example?subject=a \"b\"").as_deref(),
            Some("mailto:ada@a.example?subject=a%20%22b%22")
        );
        assert_eq!(of_web("HTTP://a.example").as_deref(), Some("http://a.example"));
        assert_eq!(
            of_web("https://a.example/é \"x\"\\").as_deref(),
            Some("https://a.example/%C3%A9%20%22x%22%5C")
        );
    }
}
