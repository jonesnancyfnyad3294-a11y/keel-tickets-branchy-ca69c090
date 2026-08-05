use crate::domain::book::Book;
use crate::domain::loan::Loan;
use crate::domain::member::Member;

/// 书目存储端口
pub trait BookRepository {
    fn find_by_id(&self, id: &str) -> Option<Book>;
    fn save(&mut self, book: Book);
    fn all(&self) -> Vec<Book>;
}

/// 会员存储端口
pub trait MemberRepository {
    fn find_by_id(&self, id: &str) -> Option<Member>;
    fn save(&mut self, member: Member);
}

/// 借阅记录存储端口
pub trait LoanRepository {
    fn find_by_id(&self, id: &str) -> Option<Loan>;
    fn save(&mut self, loan: Loan);
    fn active_for_member(&self, member_id: &str) -> Vec<Loan>;
}

/// 组合端口:一个存储实现同时提供三个仓库。
///
/// 三个 Repository trait 存在同名方法,因此这里提供带前缀的转发方法,
/// 应用层通过 `LibraryStore` 调用,避免歧义。
pub trait LibraryStore: BookRepository + MemberRepository + LoanRepository {
    fn find_book(&self, id: &str) -> Option<Book> {
        BookRepository::find_by_id(self, id)
    }
    fn save_book(&mut self, book: Book) {
        BookRepository::save(self, book);
    }
    fn all_books(&self) -> Vec<Book> {
        BookRepository::all(self)
    }
    fn find_member(&self, id: &str) -> Option<Member> {
        MemberRepository::find_by_id(self, id)
    }
    fn save_member(&mut self, member: Member) {
        MemberRepository::save(self, member);
    }
    fn find_loan(&self, id: &str) -> Option<Loan> {
        LoanRepository::find_by_id(self, id)
    }
    fn save_loan(&mut self, loan: Loan) {
        LoanRepository::save(self, loan);
    }
    fn active_loans_for_member(&self, member_id: &str) -> Vec<Loan> {
        LoanRepository::active_for_member(self, member_id)
    }
}

impl<T: BookRepository + MemberRepository + LoanRepository> LibraryStore for T {}
