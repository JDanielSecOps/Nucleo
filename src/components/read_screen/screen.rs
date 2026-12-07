use std::rc::Rc;
use ratatui::{Frame, layout::{Constraint, Direction, Layout, Rect}};





pub  fn read_screen_layout(frame: &mut Frame)-> Rc<[Rect]>{


    let layout =Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![
            Constraint::Percentage(13),
            Constraint::Percentage(80),
            Constraint::Percentage(5)
        ])
        .split(frame.area());

    return layout;
}











