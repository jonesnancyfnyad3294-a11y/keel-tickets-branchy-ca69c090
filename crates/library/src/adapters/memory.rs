use std::collections::HashMap;

use crate::domain::book::Book;
use crate::domain::loan::{Loan, LoanStatus};
use crate::domain::member::Member;
use crate::ports::{BookRepository, LoanRepository, MemberRepository};

/// 内存存储适配器(测试与原型用)
#[derive(Default)]
pub struct MemoryStore {
    pub books: HashMap<String, Book>,
    pub members: HashMap<String, Member>,
    pub loans: HashMap<String, Loan>,
}

impl BookRepository for MemoryStore {
    fn find_by_id(&self, id: &str) -> Option<Book> {
        self.books.get(id).cloned()
    }
    fn save(&mut self, book: Book) {
        self.books.insert(book.id.clone(), book);
    }
    fn all(&self) -> Vec<Book> {
        self.books.values().cloned().collect()
    }
}

impl MemberRepository for MemoryStore {
    fn find_by_id(&self, id: &str) -> Option<Member> {
        self.members.get(id).cloned()
    }
    fn save(&mut self, member: Member) {
        self.members.insert(member.id.clone(), member);
    }
}

impl LoanRepository for MemoryStore {
    fn find_by_id(&self, id: &str) -> Option<Loan> {
        self.loans.get(id).cloned()
    }
    fn save(&mut self, loan: Loan) {
        self.loans.insert(loan.id.clone(), loan);
    }
    fn active_for_member(&self, member_id: &str) -> Vec<Loan> {
        self.loans
            .values()
            .filter(|loan| loan.member_id == member_id && loan.status != LoanStatus::Returned)
            .cloned()
            .collect()
    }
}
