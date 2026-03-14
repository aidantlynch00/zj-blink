mod models;
mod version;

use std::collections::BTreeMap;
use zellij_tile::prelude::*;
use serde::Deserialize;
use serde_json;
use models::{Task, Session, TaskSpecifier};
use version::{CompatibilityInfo, SemanticVersion};

#[cfg(feature = "tracing")]
pub fn init_tracing() {
    use std::fs::File;
    use std::sync::Arc;
    use tracing_subscriber::layer::SubscriberExt;

    let file = File::create("/tmp/zj-blink.log");
    let file = match file {
        Ok(file) => file,
        Err(error) => panic!("error creating log file: {:?}", error)
    };

    let writer = tracing_subscriber::fmt::layer()
        .with_writer(Arc::new(file));

    let subscriber = tracing_subscriber::registry()
        .with(writer);

    tracing::subscriber::set_global_default(subscriber)
        .expect("failed to init tracing");
}


#[derive(Default)]
struct Plugin {
    compat_info: CompatibilityInfo,
    buffered_events: Vec<Event>,
    buffered_command: Option<Command>,
    permission_granted: Option<bool>,
    sessions: BTreeMap<String, Session>,
}

register_plugin!(Plugin);

#[derive(Deserialize)]
struct CommandBody {
    session: String,
    #[serde(flatten)]
    specifier: TaskSpecifier,
}

#[derive(Deserialize)]
#[serde(tag = "command")]
#[serde(rename_all = "kebab-case")]
enum Command {
    Add(CommandBody),
    Remove(CommandBody),
    Alert {
        #[serde(flatten)]
        body: CommandBody,
        blink: bool,
    },
    Clear(CommandBody),
}

impl ZellijPlugin for Plugin {
    #[tracing::instrument(skip_all)]
    fn load(&mut self, mut _configuration: BTreeMap<String, String>) {
        #[cfg(feature = "tracing")]
        init_tracing();
        tracing::debug!("tracing initialized");

        self.set_compatibility();

        // show plugin pane on load
        show_self(true);

        // do not subscribe to events or request permissions if not compatible
        if !self.compat_info.compatible() {
            tracing::error!("versions are incompatible");
            return;
        }

        let events = &[
            EventType::PermissionRequestResult,
            EventType::SessionUpdate,
            EventType::Timer,
        ];

        subscribe(events);
        tracing::info!("subscribed to {:?}", events);

        let permissions = &[
            PermissionType::ReadApplicationState,
        ];

        request_permission(permissions);
        tracing::info!("requested permissions {:?}", permissions);
    }

    #[tracing::instrument(skip_all)]
    fn update(&mut self, event: Event) -> bool {
        match (&self.permission_granted, &event) {
            (None, Event::PermissionRequestResult(PermissionStatus::Granted)) => {
                tracing::info!("permission granted");
                self.permission_granted = Some(true);
                self.finish_setup();
                true
            },
            (_, Event::PermissionRequestResult(PermissionStatus::Denied)) => {
                tracing::info!("permission denied, closing");
                self.permission_granted = Some(false);
                close_self();
                false
            },
            (None, _) => {
                self.buffered_events.push(event);
                false
            },
            (Some(true), _) => {
                self.handle_event(event);
                self.handle_command();
                true
            },
            (Some(false), _) => false
        }
    }

    #[tracing::instrument(skip_all)]
    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        let payload = match pipe_message.payload {
            Some(payload) => payload,
            None => return false
        };

        let command = match serde_json::from_str::<Command>(&payload) {
            Ok(command) => command,
            Err(de_err) => {
                tracing::error!("could not deserialize command: {}", de_err);
                return false;
            },
        };

        self.buffered_command = Some(command);
        self.handle_command();

        true
    }

    #[tracing::instrument(skip_all)]
    fn render(&mut self, rows: usize, cols: usize) {
        if self.compat_info.compatible() {
            self.render_sessions();
        }
        else {
            self.render_compat_info();
        }
    }
}

impl Plugin {
    #[tracing::instrument(skip_all)]
    fn handle_event(&mut self, event: Event) {
        match event {
            Event::SessionUpdate(sessions, _) => {
                tracing::debug!("handling session update event");
                self.update_session_list(sessions);
            },
            _ => { }
        }
    }

    #[tracing::instrument(skip_all)]
    fn handle_command(&mut self) {
        if let Some(command) = self.buffered_command.take() {
            match command {
                _ => { },
            }
        }
    }

    #[tracing::instrument(skip_all)]
    fn finish_setup(&mut self) {
        while self.buffered_events.len() > 0 {
            let event = self.buffered_events.pop().unwrap();
            self.handle_event(event);
        }

        self.handle_command();
    }

    #[tracing::instrument(skip_all)]
    fn update_session_list(&mut self, sessions: Vec<SessionInfo>) {
        let mut old_sessions = std::mem::replace(
            &mut self.sessions,
            BTreeMap::new()
        );

        for session in sessions {
            let name = session.name;
            let current = session.is_current_session;
            let session = old_sessions.remove(&name)
                .map_or_else(
                    || Session::new(name.clone(), current),
                    |mut old_session| {
                        old_session.set_current(current);
                        old_session
                    }
                );

            self.sessions.insert(name, session);
        }
    }

    #[tracing::instrument(skip_all)]
    fn set_compatibility(&mut self) {
        let version = get_zellij_version();
        let version = version.as_str();
        tracing::debug!("zellij version: {}", version);

        let version = SemanticVersion::try_from(version).ok();
        self.compat_info = CompatibilityInfo::new(version);
    }

    #[tracing::instrument(skip_all)]
    fn render_sessions(&self) {
        for (_, session) in &self.sessions {
            session.render();
        }
    }

    #[tracing::instrument(skip_all)]
    fn render_compat_info(&self) {
        tracing::info!("rendering compatibility info");
        let min_version = self.compat_info.min_version.to_string();

        let (help_text, actual_version) = match &self.compat_info.actual_version {
            Some(version) =>
                ("Minimum zellij version not met!", version.to_string()),
            None =>
                ("Could not parse zellij version!", String::default()),
        };

        print_text(Text::new(help_text).color_all(1));

        let table = Table::new()
            .add_row(vec!["Minimum Version   ", "Actual Version"])
            .add_styled_row(vec![
                Text::new(min_version).color_all(0),
                Text::new(actual_version).color_all(0)
            ]);

        print_table_with_coordinates(table, 0, 2, None, None);
    }
}
