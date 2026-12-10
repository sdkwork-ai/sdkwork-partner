# 加盟商会员（独立体系）落地方案

状态：独立体系已存在（`sdkwork-partner`）；P2 区域授权已实施（2026-12-10）。本文件定义
“加盟商会员”与现有伙伴体系的映射、边界和后续增量，不在会员前台（`/token-plan`、会员购买页）展示。

## 1. 边界

| 面 | 归属 | 说明 |
| --- | --- | --- |
| 会员前台（Token Plan / 天使 / 私董会） | `sdkwork-membership` | 只服务个人/企业/天使/私董会，不出现加盟商 |
| 加盟商申请与经营 | `sdkwork-partner` | 独立站点 `/partner-join/*`、独立 app-api/backend-api、独立数据库 |
| 云路由管理端 | `sdkwork-cloudrouter` | `/admin/partner/*` 提供审核与运营支撑，复用 partner SDK |

加盟商体系与会员体系只通过“客户购买会员/算力后产生的收益”结算，不共享会员目录、不共享
购买页、不共享会员订阅表。

## 2. 与现有伙伴体系的映射

现有伙伴体系是 7 级金字塔：

| 级别 | 名称 | 客户返佣池 | 加盟费 | 定位 |
| --- | --- | --- | --- | --- |
| L1 | 普通代理 | 10% | ¥5,999 | 入门分销 |
| L2 | 银牌代理 | 12% | ¥9,999 | 成长伙伴 |
| L3 | 金牌代理 | 15% | ¥19,999 | 核心渠道 |
| L4 | 战略加盟商 | 18% | ¥49,999 | 区域经营/高价值客户 |
| L5 | 城市加盟商 | 22% | ¥99,999 | 城市独家 |
| L6 | 省级加盟商 | 26% | ¥199,999 | 省域运营 |
| L7 | 区域加盟商 | 30% | ¥499,999 | 大区总经销 |

对应关系：

- **城市代理** → L5 城市加盟商
- **区域代理** → L7 区域加盟商（大区）
- **省级代理** → L6 省级加盟商
- **战略合作伙伴** → L4 战略加盟商（或 L7 以上一事一议）

L1–L3 保留为“代理/分销”层，不称为加盟商；L4–L7 对外统一称“加盟商会员”。

### 2.1 企业级 partner 与个人 partner

`partner_partner` 保存主体身份字段（`subject_type`、`organization_name`、
`unified_social_credit_code`、`legal_representative`、`registered_address`、
`business_license_url`）：

| 主体 | 允许等级 | 必填身份字段 | 说明 |
| --- | --- | --- | --- |
| 个人（`INDIVIDUAL`） | L1–L3 | 真实姓名 | 不能持有加盟商 L4+ |
| 企业（`ORGANIZATION`） | L1–L7 | 企业法定名称、统一社会信用代码、法定代表人、注册地址、营业执照 | L4+ 加盟商仅限企业 |

- 统一社会信用代码为 18 位字母数字，租户内唯一；
- 申请审核时，个人申请不能审批到 L4+；
- 管理端伙伴表单按主体类型显示不同字段，列表显示主体徽标；
- 个人申请不展示/不提交企业字段，企业字段在个人主体下清空。
- 企业主体可记录多份加盟合同（合同号、名称、起止日期、签署时间、状态、文件），同一伙伴同一时间仅一条 ACTIVE；
  个人主体同样可记录合同，但“加盟授权书”定位为 L4+ 企业；
  L4+ 等级在选择时自动切换为企业主体并禁止个人主体。

## 3. 现有能力（已落地）

- 公开入口：`/partner-join` 落地页、申请表单、申请进度、收益测算、FAQ、合规声明；
- 申请审核：`/admin/partner/applications`，通过/拒绝、指定等级、审计留痕；
- 加盟费：`partner_join_fee_payment` 登记、上级链级差提成；
- 等级与权益：`/admin/partner/levels`，7 级可配置返佣池、加盟费、权益；
- 经营：客户绑定、代理树、收益事件、结算、提现、统计；
- 合规：仅按客户消费与加盟费计酬，禁止拉人头；收益全入账本可审计。

## 4. 缺口与下一步增量

| 能力 | 现状 | 下一步 |
| --- | --- | --- |
| 区域/城市结构化授权 | 已实现 `partner_territory` + 管理端区域授权区块 | 下一阶段：区域报备与线索归属联动 |
| 合同/授权书 | **P3 已完成**：`partner_agreement` 表 + 管理端合同区块 + ACTIVE 冲突校验 | 后续支持合同模板/续签提醒 |
| 业绩考核 | 统计快照 + 运营人工判断 | 新增 `partner_performance_target`：季度/年度目标、达标率、升降级 |
| 保证金/MDF | **保证金台账已完成**：`partner_deposit_ledger` + 余额/流水/状态；MDF 无独立台账 | 下一阶段：`partner_mdf_budget` |
| 申请字段 | 主体、联系人、期望等级、邀请码、简介 | 增加区域意向、团队规模、资金能力、资质附件 |

## 5. 合规约束

- 若对外使用“加盟”并授权品牌/门店/经营模式，按《商业特许经营管理条例》评估：两店一年、
  15 日备案、30 日信息披露、书面合同、冷静期；
- 不做多层“拉人头”计酬；加盟费提成只按直接推荐关系，客户返佣只按客户消费；
- 不承诺收益、不固定转售价格；招募材料加风险提示；
- 保证金单独记账、可退；服务费与保证金分科目核算。

## 6. 实施顺序

1. **P1（已完成）**：统一 L4–L7 为“加盟商会员”命名；确认现有 7 级与 3+1 映射；不动会员前台。
2. **P2（本期已完成）**：`partner_territory` 表 + 后端区域授权 API + 管理端伙伴详情区域区块；
   伙伴列表显示区域摘要，并支持 L4+ 加盟商筛选。
3. **P3（本期已完成）**：`partner_agreement` 合同/授权书；`partner_deposit_ledger` 保证金台账
   （余额、流水、PENDING/SETTLED、REFUND 余额校验）。
4. **P4**：业绩目标、升降级、MDF、伙伴自助端。

## 7. 区域授权 API（P2）

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `GET` | `/backend/v3/api/partners/{partnerId}/territories` | 列出区域授权；`include_disabled` 可含已停用 |
| `POST` | `/backend/v3/api/partners/{partnerId}/territories` | 新增授权；同伙伴同层级同区域只能有一条 ACTIVE |
| `PATCH` | `/backend/v3/api/partners/{partnerId}/territories/{territoryId}` | 编辑授权、启停用 |
| `DELETE` | `/backend/v3/api/partners/{partnerId}/territories/{territoryId}` | 软删除并保留审计 |

规则：

- `level` 为 `CITY` / `PROVINCE` / `REGION` / `NATIONAL`；
- `CITY` 必填省编码/名称 + 市编码/名称；`PROVINCE` 必填省编码/名称；
- 独家授权在同一层级/区域不能与其它 ACTIVE 伙伴冲突，冲突返回 409；
- 同伙伴同层级同区域 ACTIVE 授权唯一（区域代理可持有多条城市授权）；停用/删除后保留历史；
- 新增/编辑/删除写 `partner_audit_log`。

## 8. 合同与保证金 API（P3）

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `GET` | `/backend/v3/api/partners/{partnerId}/agreements` | 列出合同（软删除排除） |
| `POST` | `/backend/v3/api/partners/{partnerId}/agreements` | 新增合同；同一伙伴仅一条 ACTIVE，冲突 409 `agreement_active_exists` |
| `PATCH` | `/backend/v3/api/partners/{partnerId}/agreements/{agreementId}` | 编辑合同/终止 |
| `DELETE` | `/backend/v3/api/partners/{partnerId}/agreements/{agreementId}` | 软删除并保留审计 |
| `GET` | `/backend/v3/api/partners/{partnerId}/deposit_entries` | 列出保证金流水 |
| `POST` | `/backend/v3/api/partners/{partnerId}/deposit_entries` | 登记 CHARGE/REFUND/ADJUST |
| `PATCH` | `/backend/v3/api/partners/{partnerId}/deposit_entries/{entryId}` | 仅 PENDING 可编辑；结算时再次校验退款余额 |
| `GET` | `/backend/v3/api/partners/{partnerId}/deposit_balance` | 已结算余额 + 待结算净额 |

规则：

- 合同 `start_date <= end_date`；状态 `DRAFT/ACTIVE/EXPIRED/TERMINATED`；
- 保证金金额 > 0；`CHARGE` 记 CREDIT，`REFUND` 记 DEBIT，`ADJUST` 需指定方向；
- 余额 = 已结算 CREDIT − 已结算 DEBIT；退款不得超过已结算余额；
- 保证金不允许删除，冲正使用 `ADJUST`。

## 9. 验收口径

- 会员前台无任何“加盟商”入口或页签；
- 管理端 `/admin/partner` 可完成申请审核、等级配置、加盟费登记、结算与提现；
- 新申请可按城市/省级意向提交，审核时可指定 L4–L7；
- 所有审核、等级、费用、结算动作有审计记录。
