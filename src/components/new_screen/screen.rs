use std::rc::Rc;

use ratatui::{Frame, layout::{Constraint, Direction, Layout, Rect}};





pub  fn note_screen_layout(frame: &mut Frame)-> Rc<[Rect]>{


    let layout =Layout::default()
                    .direction(Direction::Vertical)
                    .constraints(vec![
                        ratatui::layout::Constraint::Percentage(5),
                        Constraint::Percentage(90),
                        Constraint::Percentage(5)
                    ])
                    .split(frame.area());

    return layout;
}