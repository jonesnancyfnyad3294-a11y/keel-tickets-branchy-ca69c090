/// 业务规则常量(仓库事实)
pub const BORROW_PERIOD_DAYS: u32 = 14;
pub const RENEW_LIMIT: u32 = 1;
pub const RENEW_PERIOD_DAYS: u32 = 7;
pub const FINE_PER_DAY_CENTS: i64 = 50;
pub const MAX_CONCURRENT_LOANS: usize = 5;
pub const SUSPEND_AFTER_FINE_CENTS: i64 = 5_000;

/// 借阅记录状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoanStatus {
    Active,
    Renewed,
    Returned,
}

/// 借阅记录
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loan {
    pub id: String,
    pub book_id: String,
    pub member_id: String,
    /// 应还日(以天数模拟时间,第 0 天 = 系统上线日)
    pub due_at_days: u32,
    pub renewals: u32,
    pub status: LoanStatus,
}

impl Loan {
    pub fn open(
        id: impl Into<String>,
        book_id: impl Into<String>,
        member_id: impl Into<String>,
        due_at_days: u32,
    ) -> Self {
        Self {
            id: id.into(),
            book_id: book_id.into(),
            member_id: member_id.into(),
            due_at_days,
            renewals: 0,
            status: LoanStatus::Active,
        }
    }
}
