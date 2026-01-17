use crate::context::Context;
use anyhow::{Result, bail};

#[derive(Debug, PartialEq)]
pub struct Word {
    pub speed: Option<u64>,
    pub content: WordContent,
}

impl Word {
    pub fn new(word_text: &str) -> Result<Self> {
        let elts: Vec<&str> = word_text.split('@').collect();
        if elts.len() > 2 {
            bail!("too many @");
        }
        let speed: Option<u64> = elts.get(1).map(|s| s.parse::<u64>()).transpose()?;
        let word_text = elts[0];
        let mut chars = word_text.chars();
        match chars.next() {
            Some('{') => Self::parse_variable(word_text, speed),
            Some('#') => Self::parse_counter(word_text, speed),
            Some(_) => Ok(Word {
                speed,
                content: WordContent::Simple(word_text.to_string()),
            }),
            None => {
                bail!("word should not be empty")
            }
        }
    }
    fn parse_variable(word_text: &str, speed: Option<u64>) -> Result<Self> {
        if word_text.starts_with('{') && word_text.ends_with('}') {
            if word_text.len() <= 2 {
                bail!("variable may not be empty")
            }
            return Ok(Word {
                speed,
                content: WordContent::Variable(word_text[1..word_text.len() - 1].to_string()),
            });
        }
        bail!("unbalanced {{ in Variable {word_text}")
    }
    fn parse_counter(word_text: &str, speed: Option<u64>) -> Result<Self> {
        if let Some(counter_name) = word_text.strip_prefix('#') {
            if counter_name.len() <= 1 {
                bail!("counter may not be empty")
            }
            return Ok(Word {
                speed,
                content: WordContent::Counter(counter_name.to_string()),
            });
        }
        bail!("unbalanced {{ in Variable {word_text}")
    }
    pub fn resolve(&self, context: &mut Context) -> Result<String> {
        match &self.content {
            WordContent::Simple(w) => Ok(w.to_string()),
            WordContent::Variable(var_name) => context.get_variable(var_name),
            WordContent::Counter(counter_name) => context.get_counter_inc(counter_name),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum WordContent {
    Simple(String),
    Counter(String),
    Variable(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_word() {
        let w = Word::new("CQ");
        assert!(w.is_ok());
        assert_eq!(
            w.unwrap(),
            Word {
                speed: None,
                content: WordContent::Simple("CQ".to_string())
            }
        );
    }
    #[test]
    fn simple_word_speed() {
        let w = Word::new("CQ@35");
        assert!(w.is_ok());
        assert_eq!(
            w.unwrap(),
            Word {
                speed: Some(35),
                content: WordContent::Simple("CQ".to_string())
            }
        );
    }

    #[test]
    fn variable() {
        let w = Word::new("{CALLSIGN}");
        assert!(w.is_ok());
        assert_eq!(
            w.unwrap(),
            Word {
                speed: None,
                content: WordContent::Variable("CALLSIGN".to_string())
            }
        );
    }
    #[test]
    fn variable_empty() {
        let w = Word::new("{}");
        assert!(w.is_err());
    }
    #[test]
    fn variable_unbalanced() {
        let w = Word::new("{CALLSIGN");
        assert!(w.is_err());
        let err_msg = w.unwrap_err().to_string();
        assert!(err_msg.contains("unbalanced"));
    }
    #[test]
    fn counter() {
        let w = Word::new("#COUNTER");
        assert!(w.is_ok());
        assert_eq!(
            w.unwrap(),
            Word {
                speed: None,
                content: WordContent::Counter("COUNTER".to_string())
            }
        );
    }
    #[test]
    fn counter_empty() {
        let w = Word::new("#");
        assert!(w.is_err());
    }
}
