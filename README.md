# 图书管理系统(Library)

一个教学用的图书管理系统,展示 DDD + 端口适配器架构,遵循项目 skill 组的契约与结构约定。

- 语言:Rust(edition 2024,零第三方依赖)
- 时间:用"天数"模拟,避免引入时间库
- 存储:内存适配器,端口可扩展(SQLite 规划中)

结构总览见 `docs/project-structure.md`,业务约束见 `docs/constraints.md`。

```bash
cargo test
```
