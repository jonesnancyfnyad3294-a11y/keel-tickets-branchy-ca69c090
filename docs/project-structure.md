# 项目结构

> 状态:draft · 本文件是项目的推荐结构总览

## 目录结构

```text
docs/
├── product.md                     # 产品需求
└── constraints.md                 # 业务约束

crates/
└── library/                       # 唯一模块,进程内
    ├── context.md                 # 术语表
    ├── src/
    │   ├── domain/                # 纯领域模型,不依赖存储
    │   │   ├── book.rs            # Book / BookStatus
    │   │   ├── member.rs          # Member / MemberStatus
    │   │   └── loan.rs            # Loan / LoanStatus 与业务规则常量
    │   ├── ports.rs               # 存储端口(Repository trait)
    │   ├── adapters/
    │   │   └── memory.rs          # 内存适配器(当前唯一实现)
    │   └── application/           # 应用服务(用例)
    │       ├── borrowing.rs       # 借书 / 还书 / 续借
    │       └── catalog.rs         # 书目管理
    └── tests/
        ├── features/
        │   └── library.feature    # 验收场景
        └── acceptance.rs          # 验收 runner
```

## 依赖方向

- application → domain + ports
- adapters → ports
- 领域不依赖任何外部库

## 说明

- 系统无跨进程接口,不需要 `contracts/` 目录,也不需要 test-support 替身 crate
- 业务规则常量集中在 `domain/loan.rs`,存储行为通过 `ports.rs` 定义
