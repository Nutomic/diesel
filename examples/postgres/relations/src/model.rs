use diesel::{
    deserialize::{self, FromSql},
    pg::{Pg, PgValue},
    prelude::*,
    sql_types::{Array, Record},
};

use crate::schema::{authors, books, books_authors, pages};

#[derive(Queryable, Selectable, Identifiable, PartialEq, Debug, Clone)]
#[diesel(table_name = authors)]
pub struct Author {
    pub id: i32,
    pub name: String,
}

#[derive(Identifiable, Selectable, Queryable, Associations, Debug, Clone)]
#[diesel(belongs_to(Book))]
#[diesel(belongs_to(Author))]
#[diesel(table_name = books_authors)]
#[diesel(primary_key(book_id, author_id))]
pub struct BookAuthor {
    pub book_id: i32,
    pub author_id: i32,
}

#[derive(Queryable, Identifiable, Selectable, Debug, PartialEq, Clone, QueryableByName)]
#[diesel(table_name = books)]
pub struct Book {
    pub id: i32,
    pub title: String,
}

#[derive(Queryable, Selectable, Identifiable, Associations, Debug, PartialEq, QueryableByName)]
#[diesel(belongs_to(Book))]
#[diesel(table_name = pages)]
pub struct Page {
    pub id: i32,
    pub page_number: i32,
    pub content: String,
    pub book_id: i32,
}

#[derive(Queryable, Debug, PartialEq, QueryableByName)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct BookWithPages {
    #[diesel(embed)]
    pub book: Book,
    #[diesel(sql_type = Array<Record<pages::SqlType>>)]
    pub pages: Vec<Page>,
}

impl FromSql<Record<pages::SqlType>, Pg> for Page {
    fn from_sql(bytes: PgValue<'_>) -> deserialize::Result<Self> {
        let res: (i32, i32, String, i32) = FromSql::<Record<pages::SqlType>, Pg>::from_sql(bytes)?;
        Ok(Page {
            id: res.0,
            page_number: res.1,
            content: res.2,
            book_id: res.3,
        })
    }
}
