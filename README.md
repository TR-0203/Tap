# tr-factory (Monorepo)

AI 驱动的全栈应用工厂 - 按照 AI 工程规范设计的 Monorepo 架构

## 项目结构

```
tr-factory/
├── apps/
│   ├── server-rust/       # 后端：Axum + SeaORM (AI 业务逻辑注入点)
│   │   ├── src/business/  # 业务逻辑注入点
│   │   ├── src/entities/  # 实体模型
│   │   └── src/routes.rs  # 路由定义 (含 [AI_ROUTE_INJECTION] 标记)
│   ├── web-astro/         # C端：Astro + React (SEO/高性能渲染层)
│   ├── app-taro/          # 移动端：Taro React (小程序/App 适配层)
│   └── admin-react/       # B端：Vite + React 19 (复杂管理系统)
├── packages/
│   ├── contract/          # 核心：OpenAPI (YAML) 契约，AI 必须以此为准
│   ├── ui-shared/         # 共享：Tailwind 原生组件库 (纯函数组件)
│   └── logic-hooks/       # 共享：跨端 React Hooks (业务状态机复用)
├── infra/                 # 基建：Docker、CI/CD、自动化脚本
└── orchestrator.config    # AI 调度器配置
```

## 开发规范 (CLAUDE.md)

### 1. 契约优先原则 (Contract First)
- 在编写任何前后端逻辑前，必须检查 `packages/contract/schema.yaml`
- **禁止**私自修改字段名。若需新增接口，必须先更新 YAML

### 2. 代码注入位置 (Injection Points)

#### 后端 (Rust/Axum)
- **业务逻辑：** `apps/server-rust/src/business/`
- **路由定义：** `apps/server-rust/src/routes.rs` (寻找 `// [AI_ROUTE_INJECTION]` 标记)
- **实体模型：** `apps/server-rust/src/entities/`

#### 前端 (React/Astro/Taro)
- **共享组件：** `packages/ui-shared/src/components/` (必须是纯函数组件)
- **业务页面：** `apps/web-astro/src/pages/` 或 `apps/app-taro/src/pages/`
- **样式规范：** 严禁手写 CSS。必须使用 **Tailwind CSS** 类名

### 3. 技术栈约束
- **核心库：** React 19 (使用 Hooks), Lucide-React (图标), TanStack Query (请求)
- **跨端兼容：** 在 `packages/ui-shared` 编写时，优先使用 `div/span`。Taro 端已配置 HTML 插件自动转换

## 脚本命令

```bash
# 开发
pnpm dev:server      # 启动 Rust 后端
pnpm dev:web         # 启动 Astro C端
pnpm dev:admin       # 启动 React B端
pnpm dev:app         # 启动 Taro 移动端

# 构建
pnpm build           # 构建所有应用
pnpm build:server    # 构建后端
pnpm build:web       # 构建 C端

# 类型生成
pnpm gen:types       # 从 OpenAPI 契约生成类型
```

## Docker 本地开发

```bash
cd infra/docker
docker-compose up -d
```
