
use rusqlite::{Connection, Error};
use uuid::Uuid;
use crate::database::schema::Note;



pub fn create_table(connection : &Connection)-> Result<usize,Error>{


    let create_table : &str = "
        CREATE TABLE IF NOT EXISTS Note(

            id  TEXT PRIMARY KEY,
            created_on NUMERIC NOT NULL,
            note TEXT NOT NULL,
            title TEXT NOT NULL
        )";
    
    connection.execute(create_table,())
}


pub fn delete_note(connection : &Connection,id : Uuid)-> Result<usize,Error>{

        let delete_note : &str = "
            DELETE FROM Note where id=?
        ";

    connection.execute(delete_note, [id])
}



pub fn update_note(connection : &Connection,note :Note)-> Result<usize,Error>{

        let update_note : &str = "
            UPDATE Note set created_on=?, note = ?, title = ? where id=? 
        ";

    connection.execute(update_note, (note.created_on,note.note,note.title,note.id))

}


pub fn read_all_note(connection : &Connection)-> Result<Vec<Note>,rusqlite::Error>{

        let read_all_note : &str = "
            Select * FROM Note
        ";

    let mut statement =connection.prepare(read_all_note)?;

    let result = statement.query_map([], |rows|{

        Ok(Note{
            
            id:rows.get(0)?,
            created_on:rows.get(1)?, 
            note : rows.get(2)?,
            title : rows.get(3)?

        })

    })?;

    result.collect()
}

#[allow(dead_code)]
pub fn read_specific_note(connection : &Connection,id : Uuid)-> Result<usize,Error>{

        let read_specific_note : &str = "
            SELECT FROM Note where id=?
        ";

    connection.execute(read_specific_note, [id])
}


pub fn insert_note(connection : &Connection,note :Note)-> Result<usize,Error>{



        let insert_note : &str = "
            INSERT INTO NOTE (id,created_on,note,title) VALUES (?,?,?,?)
            ON CONFLICT(id) DO UPDATE SET 
            note = excluded.note,
            title = excluded.title;
        ";
 
    connection.execute(insert_note, (note.id,note.created_on,note.note,note.title))
}

