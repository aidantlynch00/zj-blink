use std::collections::BTreeMap;
use serde::Deserialize;
use ansi_term::Color;

#[derive(Deserialize)]
#[serde(untagged)]
pub enum TaskSpecifier {
    Both {
        uid: String,
        name: String,
    },
    Uid {
        uid: String
    },
    Name {
        name: String
    },
}

impl TaskSpecifier {
    pub fn uid(&self) -> &String {
        match self {
            TaskSpecifier::Both { uid, .. } => &uid,
            TaskSpecifier::Uid { uid } => &uid,
            TaskSpecifier::Name { name } => &name,
        }
    }

    pub fn name(&self) -> Option<&String> {
        match self {
            TaskSpecifier::Both { name, .. } => Some(&name),
            TaskSpecifier::Uid { .. } => None,
            TaskSpecifier::Name { name } => Some(&name),
        }
    }
}


pub struct Task {
    name: String,
    alert: Option<bool>,
}

pub struct Session {
    name: String,
    current: bool,
    alerts: BTreeMap<String, Task>,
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
