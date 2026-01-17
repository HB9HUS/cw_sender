use super::word::Word;
use crate::cw::CwElement;
use crate::{context::Context, cw::CwConverter};
use anyhow::{Result, bail};
use core::fmt;
use std::collections::VecDeque;

#[derive(Debug)]
pub enum MessageError {
    InvalidVariable(String),
    EmptyText,
}

impl fmt::Display for MessageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let t = match self {
            MessageError::EmptyText => "Text is empty",
            MessageError::InvalidVariable(_) => "Invalid Variable",
        };
        write!(f, "{}", t)
    }
}

impl std::error::Error for MessageError {}

#[derive(Debug, PartialEq)]
pub struct Message {
    speed: u64,
    words: Vec<Word>,
}

impl Message {
    pub fn new(speed: u64, msg_text: &str) -> Result<Self> {
        if msg_text.is_empty() {
            bail!(MessageError::EmptyText)
        }
        let words = Self::parse_text(msg_text)?;
        Ok(Self { speed, words })
    }
    fn parse_text(msg_text: &str) -> Result<Vec<Word>> {
        msg_text
            .split_whitespace()
            .into_iter()
            .map(Word::new)
            .collect()
    }
    pub fn generate(&self, context: &mut Context) -> Result<VecDeque<CwElement>> {
        let mut text = String::new();
        for w in &self.words {
            let word_text = w.resolve(context)?;
            text.push_str(&word_text);
            text.push(' ');
        }
        let text = text.trim_end();
        let cwc = CwConverter::new();
        let mut res = cwc.convert_text(text);
        res.push_front(CwElement::SetWpm(self.speed));
        Ok(res)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::word::{Word, WordContent::Simple};

    #[test]
    fn simple_msg() {
        let m = Message::new(20, "CQ CQ");
        assert!(m.is_ok());
        assert_eq!(
            m.unwrap(),
            Message {
                speed: 20,
                words: vec![
                    Word {
                        speed: None,
                        content: Simple("CQ".to_string())
                    },
                    Word {
                        speed: None,
                        content: Simple("CQ".to_string())
                    }
                ],
            }
        );
    }
    #[test]
    fn msg_generate() {
        let m = Message::new(20, "CQ CQ").unwrap();
        let vars = HashMap::new();
        let mut context = Context::new(vars);
        let mut t = m.generate(&mut context).unwrap().into_iter();
        assert_eq!(t.next(), Some(CwElement::SetWpm(20)));
        assert_eq!(t.next(), Some(CwElement::Dah));
        assert_eq!(t.next(), Some(CwElement::InterElementSpace));
        assert_eq!(t.next(), Some(CwElement::Dit));
        assert_eq!(t.next(), Some(CwElement::InterElementSpace));
        assert_eq!(t.next(), Some(CwElement::Dah));
        assert_eq!(t.next(), Some(CwElement::InterElementSpace));
        assert_eq!(t.next(), Some(CwElement::Dit));
        assert_eq!(t.next(), Some(CwElement::CharacterSpace));
    }
    #[test]
    fn msg_counter() {
        let m = Message::new(20, "#CNT").unwrap();
        let vars = HashMap::new();
        let mut context = Context::new(vars);
        let mut t = m.generate(&mut context).unwrap().into_iter();
        assert_eq!(t.next(), Some(CwElement::SetWpm(20)));
        assert_eq!(t.next(), Some(CwElement::Dit));
    }
}
