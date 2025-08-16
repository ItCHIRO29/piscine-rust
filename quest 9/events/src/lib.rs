use chrono::Duration;
// use colored::*;

#[derive(Debug, Eq, PartialEq)]
pub enum Position {
    Top,
    Bottom,
    Center,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Notification {
    pub size: u32,
    pub color: (u8, u8, u8),
    pub position: Position,
    pub content: String,
}

#[derive(Debug)]
pub enum Event<'a> {
    Remainder(&'a str),
    Registration(Duration),
    Appointment(&'a str),
    Holiday,
}

use std::fmt;

impl fmt::Display for Notification {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(
            f,
            "({:?}, {:?}, {:?}, {:?})",
            self.position, self.size, self.color, self.content
        )
        // todo!()
    }
}

// use Event::*;

impl Event<'_> {
    pub fn notify(&self) -> Notification {
        fn format_duration(dur: chrono::Duration) -> String {
            let total_seconds = dur.num_seconds();
            let hours = total_seconds / 3600;
            let minutes = (total_seconds % 3600) / 60;
            let seconds = total_seconds % 60;
            format!("{:02}H:{:02}M:{:02}S", hours, minutes, seconds)
        }
        // todo!()
        match self {
            Event::Remainder(txt) => {
                let color = (50, 50, 50);
                Notification {
                    size: 50,
                    color,
                    position: Position::Bottom,
                    // content: txt.truecolor(color.0, color.1, color.2).to_string(),
                    content: txt.to_string(),
                }
            }
            Event::Registration(dur) => {
                let color = (255, 2, 22);
                let dur1 = format_duration(*dur);
                Notification {
                    size: 30,
                    color,
                    position: Position::Top,
                    content: format!("You have {dur1} left before the registration ends"),
                }
            }
            Event::Appointment(app) => {
                let color = (200, 200, 3);
                Notification {
                    size: 100,
                    color,
                    position: Position::Center,
                    // content: app.truecolor(color.0, color.1, color.2).to_string(),
                    content: app.to_string(),
                }
            }
            Event::Holiday => {
                let color = (0, 255, 0);
                Notification {
                    size: 25,
                    color,
                    position: Position::Top,
                    content: "Enjoy your holiday"
                        // .truecolor(color.0, color.1, color.2)
                        .to_string(),
                }
            } // _ => {}
        }
    }
}
