use anyhow::{Result, anyhow};
use std::collections::HashMap;

pub struct Context {
    variables: HashMap<String, String>,
    counters: HashMap<String, Counter>,
}

struct Counter {
    current: u32,
}

impl Context {
    pub fn new(variables: HashMap<String, String>) -> Self {
        Self {
            variables,
            counters: HashMap::new(),
        }
    }
    pub fn get_variable(&self, var_name: &str) -> Result<String> {
        self.variables
            .get(var_name)
            .ok_or(anyhow!("unknown variable {var_name}"))
            .cloned()
    }
    pub fn get_counter_inc(&mut self, counter_name: &str) -> Result<String> {
        dbg!("getting counter {counter_name}");
        match self.counters.get(counter_name) {
            Some(c) => {
                let res = c.current;
                self.counters.insert(
                    counter_name.to_string(),
                    Counter {
                        current: c.current + 1,
                    },
                );
                Ok(format!("{res}"))
            }
            None => {
                self.counters
                    .insert(counter_name.to_string(), Counter { current: 2 });
                Ok("1".to_string())
            }
        }
    }
}
