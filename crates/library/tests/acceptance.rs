//! 验收 runner:把 `tests/features/library.feature` 的场景映射为可执行测试。
//! 注入内存适配器(MemoryStore)作为存储替身。

use library::adapters::memory::MemoryStore;
use library::application::borrowing::{borrow_book, renew_loan, return_book};
use library::domain::book::{Book, BookStatus};
use library::domain::member::{Member, MemberStatus};
use library::ports::{BookRepository, MemberRepository};

fn seed(store: &mut MemoryStore) {
    store.books.insert(
        "b1".into(),
        Book::new("b1", "Rust 程序设计", "张亮", "978-7-111"),
    );
    store.members.insert("m1".into(), Member::new("m1", "Alice"));
}

/// Scenario: 会员正常借书
#[test]
fn member_borrows_available_book() {
    let mut store = MemoryStore::default();
    seed(&mut store);

    let loan_id = borrow_book(&mut store, "b1", "m1", 1).unwrap();
    assert_eq!(store.books.get("b1").unwrap().status, BookStatus::Borrowed);
    assert_eq!(store.loans.get(&loan_id).unwrap().due_at_days, 15);
}

/// Scenario: 停借会员不能借书
#[test]
fn suspended_member_cannot_borrow() {
    let mut store = MemoryStore::default();
    store
        .books
        .insert("b1".into(), Book::new("b1", "Rust", "A", "978-0"));
    let mut member = Member::new("m1", "Bob");
    member.status = MemberStatus::Suspended;
    member.outstanding_fine_cents = 5_000;
    store.members.insert("m1".into(), member);

    let err = borrow_book(&mut store, "b1", "m1", 1).unwrap_err();
    assert_eq!(err.0, "member is suspended");
}

/// Scenario: 超过借阅上限不能借书
#[test]
fn concurrent_loan_limit() {
    let mut store = MemoryStore::default();
    store.members.insert("m1".into(), Member::new("m1", "Carol"));
    for i in 0..5 {
        let id = format!("b{i}");
        store
            .books
            .insert(id.clone(), Book::new(id.clone(), "Rust", "A", "978-0"));
        borrow_book(&mut store, &id, "m1", 1).unwrap();
    }
    store
        .books
        .insert("b9".into(), Book::new("b9", "Rust", "A", "978-0"));

    let err = borrow_book(&mut store, "b9", "m1", 1).unwrap_err();
    assert_eq!(err.0, "concurrent loan limit reached");
}

/// Scenario: 逾期还书产生罚款
#[test]
fn overdue_return_incurs_fine() {
    let mut store = MemoryStore::default();
    seed(&mut store);

    let loan_id = borrow_book(&mut store, "b1", "m1", 1).unwrap();
    let fine = return_book(&mut store, &loan_id, 20).unwrap();
    assert_eq!(fine, 250, "逾期 5 天,每天 50 分");
    assert_eq!(store.books.get("b1").unwrap().status, BookStatus::Available);
    assert_eq!(store.members.get("m1").unwrap().outstanding_fine_cents, 250);
}

/// Scenario: 续借延长应还日
#[test]
fn renew_moves_due_date() {
    let mut store = MemoryStore::default();
    seed(&mut store);

    let loan_id = borrow_book(&mut store, "b1", "m1", 1).unwrap();
    let due = renew_loan(&mut store, &loan_id, 10).unwrap();
    assert_eq!(due, 17, "续借 7 天");
}

/// Scenario: 超过续借次数不能续借
#[test]
fn renew_limit_reached() {
    let mut store = MemoryStore::default();
    seed(&mut store);

    let loan_id = borrow_book(&mut store, "b1", "m1", 1).unwrap();
    renew_loan(&mut store, &loan_id, 10).unwrap();
    let err = renew_loan(&mut store, &loan_id, 11).unwrap_err();
    assert_eq!(err.0, "renew limit reached");
}
