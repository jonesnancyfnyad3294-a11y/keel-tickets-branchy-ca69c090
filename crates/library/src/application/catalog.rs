use crate::domain::book::Book;
use crate::ports::BookRepository;

/// 添加书目
pub fn add_book(books: &mut dyn BookRepository, book: Book) {
    books.save(book);
}

/// 列出全部书目
pub fn list_books(books: &dyn BookRepository) -> Vec<Book> {
    books.all()
}
