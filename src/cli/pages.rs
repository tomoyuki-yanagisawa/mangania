use std::fmt;

/// A one-based page range such as `3`, `2-5`, or `4-`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pages {
    first: usize,
    last: Option<usize>,
}

impl Pages {
    /// Every page, including pages that do not exist yet.
    pub fn all() -> Self {
        Self {
            first: 1,
            last: None,
        }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let (first, last) = match text.split_once('-') {
            None => {
                let page = parse_page(text)?;
                (page, Some(page))
            }
            Some((start, end)) => {
                let first = if start.is_empty() {
                    1
                } else {
                    parse_page(start)?
                };
                let last = if end.is_empty() {
                    None
                } else {
                    Some(parse_page(end)?)
                };
                (first, last)
            }
        };
        if let Some(last) = last
            && last < first
        {
            return Err(format!("page range ends before it starts: {text}"));
        }
        Ok(Self { first, last })
    }

    pub fn contains(self, page: usize) -> bool {
        page >= self.first && self.last.is_none_or(|last| page <= last)
    }
}

impl fmt::Display for Pages {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.last {
            Some(last) => write!(f, "{}-{last}", self.first),
            None => write!(f, "{}-", self.first),
        }
    }
}

fn parse_page(text: &str) -> Result<usize, String> {
    let page = text
        .parse()
        .map_err(|_| format!("invalid page number: {text}"))?;
    if page == 0 {
        return Err("page numbers are 1-based".to_string());
    }
    Ok(page)
}

#[cfg(test)]
mod tests {
    use super::Pages;

    #[test]
    fn parses_single_pages_and_ranges() {
        assert_eq!(
            Pages::parse("3"),
            Ok(Pages {
                first: 3,
                last: Some(3)
            })
        );
        assert_eq!(
            Pages::parse("2-5"),
            Ok(Pages {
                first: 2,
                last: Some(5)
            })
        );
        assert_eq!(
            Pages::parse("4-"),
            Ok(Pages {
                first: 4,
                last: None
            })
        );
        assert_eq!(
            Pages::parse("-3"),
            Ok(Pages {
                first: 1,
                last: Some(3)
            })
        );
    }

    #[test]
    fn rejects_invalid_ranges() {
        assert!(Pages::parse("0").is_err());
        assert!(Pages::parse("5-2").is_err());
        assert!(Pages::parse("a-b").is_err());
    }

    #[test]
    fn matches_only_the_requested_pages() {
        let pages = Pages::parse("2-3").unwrap();
        assert!(!pages.contains(1));
        assert!(pages.contains(2));
        assert!(pages.contains(3));
        assert!(!pages.contains(4));
    }
}
