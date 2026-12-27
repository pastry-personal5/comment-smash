use crate::live::{self, Update};
use iced::{
    Alignment, Element, Length, Subscription, Task, Theme,
    widget::{button, column, container, row, scrollable, text},
};
use serde::Deserialize;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};

const FIXTURE: &str =
    include_str!("../../data/epl-2026-12-28/manchester-united-vs-nottingham-forest.yaml");

pub fn run() -> iced::Result {
    iced::application(Window::new, Window::update, Window::view)
        .title("Comment Smash")
        .theme(Theme::Dark)
        .subscription(Window::subscription)
        .window_size((1500.0, 900.0))
        .run()
}

#[derive(Deserialize)]
struct Fixture {
    #[serde(rename = "match")]
    details: Match,
    teams: Teams,
}

#[derive(Deserialize)]
struct Match {
    season: String,
    competition: String,
    kickoff_kst: String,
}

#[derive(Deserialize)]
struct Teams {
    home: Team,
    away: Team,
}

#[derive(Deserialize)]
struct Team {
    name: String,
}

struct Window {
    fixture: Fixture,
    session: Option<Session>,
    status: String,
    captions: String,
}

struct Session {
    stop: Option<oneshot::Sender<()>>,
    updates: mpsc::UnboundedReceiver<Update>,
}

#[derive(Debug, Clone)]
enum Message {
    Start,
    Stop,
    Poll,
    Finished(Result<Option<String>, String>),
}

impl Window {
    fn new() -> Self {
        Self {
            fixture: serde_yaml::from_str(FIXTURE).expect("valid bundled fixture YAML"),
            session: None,
            status: "Ready · macOS default audio input".into(),
            captions: String::new(),
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Start if self.session.is_none() => {
                let (stop, stop_rx) = oneshot::channel();
                let (updates_tx, updates) = mpsc::unbounded_channel();
                self.session = Some(Session {
                    stop: Some(stop),
                    updates,
                });
                self.captions.clear();
                self.status = "Connecting to oMLX…".into();
                return Task::perform(live::run(stop_rx, updates_tx), Message::Finished);
            }
            Message::Stop => {
                if let Some(session) = &mut self.session
                    && let Some(stop) = session.stop.take()
                {
                    let _ = stop.send(());
                    self.status = "Stopping and finalizing captions…".into();
                }
            }
            Message::Poll => self.receive_captions(),
            Message::Finished(result) => {
                self.receive_captions();
                self.session = None;
                self.status = match result {
                    Ok(Some(text)) => {
                        self.captions = text;
                        "Stopped".into()
                    }
                    Ok(None) => "Stopped".into(),
                    Err(error) => error,
                };
            }
            Message::Start => {}
        }
        Task::none()
    }

    fn receive_captions(&mut self) {
        if let Some(session) = &mut self.session {
            while let Ok(update) = session.updates.try_recv() {
                match update {
                    Update::Listening if session.stop.is_some() => {
                        self.status = "Listening · macOS default audio input".into();
                    }
                    Update::Caption(delta) => self.captions.push_str(&delta),
                    Update::Listening => {}
                }
            }
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.session.is_some() {
            iced::time::every(Duration::from_millis(80)).map(|_| Message::Poll)
        } else {
            Subscription::none()
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let fixture = &self.fixture;
        let date = fixture.details.kickoff_kst.get(..10).unwrap_or_default();
        let time = fixture.details.kickoff_kst.get(11..16).unwrap_or_default();
        let caption = if self.captions.is_empty() {
            "Captions will appear here."
        } else {
            &self.captions
        };
        let controls = row![
            button("Start").on_press_maybe(self.session.is_none().then_some(Message::Start)),
            button("Stop").on_press_maybe(
                self.session
                    .as_ref()
                    .is_some_and(|session| session.stop.is_some())
                    .then_some(Message::Stop),
            ),
            text(&self.status).size(15).width(Length::Fill),
        ]
        .spacing(12)
        .align_y(Alignment::Center);

        column![
            text(format!(
                "{} vs {}",
                fixture.teams.home.name, fixture.teams.away.name
            ))
            .size(29),
            text(format!(
                "{} {} · {date} at {time} KST",
                fixture.details.competition, fixture.details.season
            ))
            .size(16),
            container(
                scrollable(text(caption).size(26).width(Length::Fill))
                    .height(Length::Fill)
                    .anchor_bottom()
            )
            .padding(16)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(container::rounded_box),
            controls,
        ]
        .spacing(16)
        .padding(24)
        .into()
    }
}
