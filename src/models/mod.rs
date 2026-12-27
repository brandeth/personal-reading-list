mod book;
mod library_entry;
mod shelf;
mod user;

pub use book::{Book, BookFactory, BookMetadata};
pub use library_entry::LibraryEntry;
pub use shelf::{DefaultShelf, Shelf, ShelfFactory, ShelfPolicy};
pub use user::{User, UserFactory};
