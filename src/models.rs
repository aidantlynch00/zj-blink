use std::collections::BTreeMap;
use ansi_term::Color;

pub struct Alert {
    uid: String,
    name: String,
    blink: bool,
}

pub struct Session {
    name: String,
    current: bool,
    alerts: BTreeMap<String, Alert>,
}

impl Session {
    pub fn new(name: String, current: bool) -> Self {
        Self {
            name,
            current,
            alerts: BTreeMap::new(),
        }
    }

    pub fn set_current(&mut self, current: bool) {
        self.current = current;
    }

    pub fn render(&self) {
        let header_style = match self.current {
            true => Color::Green.bold(),
            false => Color::White.bold(),
        };

        println!("{}", header_style.paint(&self.name));
    }
}
