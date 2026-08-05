use crate::domain::book::BookStatus;
use crate::domain::loan::{
    Loan, LoanStatus, BORROW_PERIOD_DAYS, FINE_PER_DAY_CENTS, MAX_CONCURRENT_LOANS,
    RENEW_LIMIT, RENEW_PERIOD_DAYS, SUSPEND_AFTER_FINE_CENTS,
};
use crate::domain::member::MemberStatus;
use crate::ports::LibraryStore;

/// 借阅流程错误
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BorrowingError(pub String);

/// 借书用例:会员借出一本书
pub fn borrow_book(
    store: &mut dyn LibraryStore,
    book_id: &str,
    member_id: &str,
    now_days: u32,
) -> Result<String, BorrowingError> {
    let member = store
        .find_member(member_id)
        .ok_or_else(|| BorrowingError("member not found".into()))?;
    if member.status == MemberStatus::Suspended {
        return Err(BorrowingError("member is suspended".into()));
    }
    if store.active_loans_for_member(member_id).len() >= MAX_CONCURRENT_LOANS {
        return Err(BorrowingError("concurrent loan limit reached".into()));
    }
    let mut book = store
        .find_book(book_id)
        .ok_or_else(|| BorrowingError("book not found".into()))?;
    if book.status != BookStatus::Available {
        return Err(BorrowingError("book is not available".into()));
    }
    book.status = BookStatus::Borrowed;
    store.save_book(book);

    let loan = Loan::open(
        format!("loan-{book_id}"),
        book_id,
        member_id,
        now_days + BORROW_PERIOD_DAYS,
    );
    let loan_id = loan.id.clone();
    store.save_loan(loan);
    Ok(loan_id)
}

/// 还书用例:归还并计算逾期罚款
pub fn return_book(
    store: &mut dyn LibraryStore,
    loan_id: &str,
    now_days: u32,
) -> Result<i64, BorrowingError> {
    let mut loan = store
        .find_loan(loan_id)
        .ok_or_else(|| BorrowingError("loan not found".into()))?;
    if loan.status == LoanStatus::Returned {
        return Err(BorrowingError("loan already returned".into()));
    }
    let overdue_days = now_days.saturating_sub(loan.due_at_days);
    let fine_cents = i64::from(overdue_days) * FINE_PER_DAY_CENTS;

    loan.status = LoanStatus::Returned;
    store.save_loan(loan.clone());

    let mut book = store
        .find_book(&loan.book_id)
        .ok_or_else(|| BorrowingError("book not found".into()))?;
    book.status = BookStatus::Available;
    store.save_book(book);

    if fine_cents > 0 {
        if let Some(mut member) = store.find_member(&loan.member_id) {
            member.outstanding_fine_cents += fine_cents;
            if member.outstanding_fine_cents >= SUSPEND_AFTER_FINE_CENTS {
                member.status = MemberStatus::Suspended;
            }
            store.save_member(member);
        }
    }
    Ok(fine_cents)
}

/// 续借用例
pub fn renew_loan(
    store: &mut dyn LibraryStore,
    loan_id: &str,
    now_days: u32,
) -> Result<u32, BorrowingError> {
    let mut loan = store
        .find_loan(loan_id)
        .ok_or_else(|| BorrowingError("loan not found".into()))?;
    if loan.status != LoanStatus::Active && loan.status != LoanStatus::Renewed {
        return Err(BorrowingError("loan is not active".into()));
    }
    if loan.renewals >= RENEW_LIMIT {
        return Err(BorrowingError("renew limit reached".into()));
    }
    loan.renewals += 1;
    loan.due_at_days = now_days + RENEW_PERIOD_DAYS;
    loan.status = LoanStatus::Renewed;
    store.save_loan(loan.clone());
    Ok(loan.due_at_days)
}
