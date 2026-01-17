use std::collections::{HashMap, VecDeque};

pub struct CwConverter {
    char_lookup: HashMap<char, &'static str>,
}

impl CwConverter {
    pub fn new() -> Self {
        let mut char_lookup = HashMap::new();
        for (ch, code) in PAIRS {
            char_lookup.insert(ch, code);
        }
        Self { char_lookup }
    }

    pub fn convert_text(&self, text: &str) -> VecDeque<CwElement> {
        let upper_text = text.to_uppercase();
        let mut res = VecDeque::new();
        for c in upper_text.trim().chars() {
            if c.is_whitespace() {
                res.pop_back(); // remove unnecessary character space
                res.push_back(CwElement::WordSpace);
                continue;
            }
            if let Some(code) = self.char_lookup.get(&c) {
                for element in code.chars() {
                    match element {
                        '.' => res.push_back(CwElement::Dit),
                        _ => res.push_back(CwElement::Dah),
                    }
                    res.push_back(CwElement::InterElementSpace);
                }
                // remove unnecessary pause and add character space
                res.pop_back();
                res.push_back(CwElement::CharacterSpace);
            } else {
                // currently we just ignore unknown characters
                continue;
            }
        }
        res.pop_back(); // remove last unnecessary character space
        res
    }
}

#[derive(Debug, PartialEq)]
pub enum CwElement {
    Dit,
    Dah,
    InterElementSpace,
    CharacterSpace,
    WordSpace,
    SetWpm(u64), // The "Context" change is part of the stream
}

pub const PAIRS: [(char, &str); 39] = [
    ('A', ".-"),
    ('B', "-..."),
    ('C', "-.-."),
    ('D', "-.."),
    ('E', "."),
    ('F', "..-."),
    ('G', "--."),
    ('H', "...."),
    ('I', ".."),
    ('J', ".---"),
    ('K', "-.-"),
    ('L', ".-.."),
    ('M', "--"),
    ('N', "-."),
    ('O', "---"),
    ('P', ".--."),
    ('Q', "--.-"),
    ('R', ".-."),
    ('S', "..."),
    ('T', "-"),
    ('U', "..-"),
    ('V', "...-"),
    ('W', ".--"),
    ('X', "-..-"),
    ('Y', "-.--"),
    ('Z', "--.."),
    ('1', ".----"),
    ('2', "..---"),
    ('3', "...--"),
    ('4', "....-"),
    ('5', "....."),
    ('6', "-...."),
    ('7', "--..."),
    ('8', "---.."),
    ('9', "----."),
    ('0', "-----"),
    ('?', "..--.."),
    ('/', "-..-."),
    ('=', "-...-"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_convert() {
        let cwc = CwConverter::new();
        let mut res = cwc.convert_text("CE T");
        assert_eq!(res.pop_front(), Some(CwElement::Dah));
        assert_eq!(res.pop_front(), Some(CwElement::InterElementSpace));
        assert_eq!(res.pop_front(), Some(CwElement::Dit));
        assert_eq!(res.pop_front(), Some(CwElement::InterElementSpace));
        assert_eq!(res.pop_front(), Some(CwElement::Dah));
        assert_eq!(res.pop_front(), Some(CwElement::InterElementSpace));
        assert_eq!(res.pop_front(), Some(CwElement::Dit));
        assert_eq!(res.pop_front(), Some(CwElement::CharacterSpace));
        assert_eq!(res.pop_front(), Some(CwElement::Dit));
        assert_eq!(res.pop_front(), Some(CwElement::WordSpace));
        assert_eq!(res.pop_front(), Some(CwElement::Dah));
        assert_eq!(res.pop_front(), None);
    }
}
