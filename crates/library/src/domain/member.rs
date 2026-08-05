/// 会员状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemberStatus {
    Active,
    Suspended,
}

/// 会员
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub id: String,
    pub name: String,
    pub status: MemberStatus,
    /// 未缴罚款,单位:分
    pub outstanding_fine_cents: i64,
}

impl Member {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            status: MemberStatus::Active,
            outstanding_fine_cents: 0,
        }
    }
}
