# 借阅

Scenario: 会员正常借书
  Given 会员 Alice 状态正常,书《Rust 程序设计》可借
  When Alice 借出该书
  Then 书状态变为已借出,应还日为借出日 + 14 天

Scenario: 停借会员不能借书
  Given 会员 Bob 罚款达到 50 元,状态为停借
  When Bob 尝试借书
  Then 借书失败,提示会员已停借

Scenario: 超过借阅上限不能借书
  Given 会员 Carol 已借出 5 本
  When Carol 尝试借第 6 本
  Then 借书失败,提示达到同时借阅上限

Scenario: 逾期还书产生罚款
  Given 会员 Alice 借出《Rust 程序设计》,应还日已过 5 天
  When Alice 归还该书
  Then 产生罚款 250 分,书状态变为可借

Scenario: 续借延长应还日
  Given 会员 Alice 借出《Rust 程序设计》,第 10 天
  When Alice 续借
  Then 应还日延长 7 天,续借次数变为 1

Scenario: 超过续借次数不能续借
  Given 会员 Alice 已续借 1 次
  When Alice 再次续借
  Then 续借失败,提示达到续借上限
