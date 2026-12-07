use std::rc::Rc;

use chrono_tz::Asia::Kolkata;
use ratatui::{layout::{Constraint, Direction, Flex::SpaceAround, Layout, Rect}, style::Style, widgets::{Block, Borders, Row, Table}};

use crate::database::schema::Note;






pub fn notes_list_table (table_content : Vec<Note>) -> Table<'static>{



        let header = Row::new(["Notes"])
        .style(Style::new().bold())
        .bottom_margin(1);


        let row_data : Vec<Row> = table_content.iter().map(|note|{
            let formatted_date = note.created_on.with_timezone(&Kolkata).format("%a %d %b %Y %I:%M:%S %p").to_string();
            Row::new([format!("{}\n{}",formatted_date,note.title)]).height(2).bottom_margin(1)
        }).collect();

        let widths =[
            Constraint::Percentage(90),
        ];

        let table = Table::new(row_data, widths)
        .block(Block::default().borders(Borders::ALL))
        .header(header)
        .column_spacing(1)
        .row_highlight_style(Style::new().bg(ratatui::style::Color::LightGreen)); 


        return table;
}



pub fn notes_screen_help(note_screen_help_area : Rect,note_screen_help : Vec<&str>)-> Rc<[Rect]> {

    
    let note_screen_help_constraints : Vec<Constraint>=note_screen_help.iter()
        .map(|item| Constraint::Length(item.len() as u16)).collect();


    let notes_screen_help = Layout::default()
        .direction(Direction::Horizontal)
        .flex(SpaceAround)
        .constraints(note_screen_help_constraints)
        .split(note_screen_help_area);

    return  notes_screen_help;
}