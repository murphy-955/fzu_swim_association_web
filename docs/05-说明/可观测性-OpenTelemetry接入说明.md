# 可观测性接入说明（OpenTelemetry + OTLP/gRPC）

> 适用分支：develop
> 方案定位：**战时观测**。业务一年只有几天高流量，平时零开销不采集；流量高峰期间临时租用服务器部署观测后端，应用挂载 Java Agent 上报链路数据。

## 1. 方案架构

```
生产机（4GB）                          临时服务器（2C2G 即可）
┌──────────────────────┐  OTLP/gRPC   ┌────────────────────────┐
│ Spring Boot 应用      │  ──────────→ │ Tempo   (链路存储,4317) │
│  + opentelemetry-    │   4317       │ Grafana (看板,3000)     │
│    javaagent.jar     │              │  ↑ Docker Compose 一键起 │
└──────────────────────┘              └────────────────────────┘
```

- **平时**：应用不带 `-javaagent` 启动，代码中的 `@WithSpan` 注解为 provided 作用域的空注解，**零开销、零依赖**。
- **战时**：临时服务器 `docker compose up -d` 拉起观测栈；生产机通过环境变量 `OTEL_ENDPOINT` 重启应用开启上报。
- **战后**：去掉 `OTEL_ENDPOINT` 重启应用，导出需要留档的数据，销毁临时服务器。

## 2. 代码打点说明

- 依赖：`opentelemetry-instrumentation-annotations`（provided 作用域，见 `backend/pom.xml`）。
- 打点范围：13 条业务链路，每条链路覆盖 **Controller → Service → Mapper** 三层，在方法级添加 `@WithSpan` 注解。
- 注解本身不产生数据；只有启动时挂载 Java Agent，注解才会被织入生成 Span。
- Agent 同时自动覆盖 HTTP 入站请求、JDBC（MySQL）、Redis 调用的埋点，无需额外代码。
- Mapper 层为 MyBatis 接口，接口上的 `@WithSpan` 作为分层标记保留；链路中实际的 SQL 节点由 Agent 的 JDBC 自动埋点生成（显示为 `SELECT detail_db.xxx`），Redis 节点显示为 `EVALSHA`/`GET` 等命令名。

已完成的端到端验证（develop 分支，Docker 版观测栈 + 本地 MySQL/Redis）：请求 `GET /activity/getNewsList` 后，Tempo 中可见完整链路 `GET /activity/getNewsList → NewsController.getNewsList → NewsService.getNewsList → SELECT detail_db.news → EVALSHA(Redis)`。

## 3. 组件清单

| 文件 | 作用 |
|---|---|
| `observability/docker-compose.yml` | Tempo + Grafana 编排，临时服务器一键拉起 |
| `observability/tempo.yaml` | Tempo 配置，OTLP/gRPC 监听 4317 |
| `observability/grafana-datasources.yaml` | Grafana 自动挂载 Tempo 数据源 |
| `observability/download-agent.sh` | 下载 opentelemetry-javaagent.jar 到 `observability/agent/`（Maven 中央仓库） |
| `start.sh` | 新增 `OTEL_ENDPOINT` / `OTEL_SAMPLE_RATE` 开关 |

## 4. 平时准备（一次性）

```bash
# 在生产机执行一次，把 agent jar 备好（战时不下外网）
./observability/download-agent.sh
```

## 5. 战时启用流程

**第一步：临时服务器部署观测后端**（提前 1~2 天）

```bash
# 将 observability/ 目录传到临时服务器后：
cd observability
docker compose up -d
# 防火墙/安全组：4317 对生产机开放；3000 仅对管理员 IP 开放
```

**第二步：生产机开启上报**（流量爬坡前完成，需重启应用）

```bash
# 采样率默认 1.0（全量），可用 OTEL_SAMPLE_RATE=0.1 等覆盖
OTEL_ENDPOINT=http://<临时服务器IP>:4317 ./start.sh
```

**第三步：查看链路**

浏览器访问 `http://<临时服务器IP>:3000`（Grafana 已配置匿名只读）→ Explore → Tempo → 查询 service.name = `fzuswimassociation`。

**第四步：战后关闭**

```bash
./start.sh        # 不带 OTEL_ENDPOINT，即恢复零开销模式
# 如需留档：先在 Grafana 导出/截图，再销毁临时服务器
```

## 6. 本地联调验证方法（Docker）

开发机上可完整复现战时链路（MySQL/Redis 用本地实例，与应用 dev 配置一致）：

```bash
# 1. 拉起观测栈
cd observability && docker compose up -d

# 2. 下载 agent（首次）
./download-agent.sh

# 3. 打包并带 agent 启动应用（dev 环境）
cd ../backend
mvn clean package spring-boot:repackage -DskipTests
java -javaagent:../observability/agent/opentelemetry-javaagent.jar \
     -Dotel.service.name=fzuswimassociation \
     -Dotel.exporter.otlp.endpoint=http://localhost:4317 \
     -Dotel.exporter.otlp.protocol=grpc \
     -Dotel.metrics.exporter=none -Dotel.logs.exporter=none \
     -jar target/fzuswimassociation.jar --spring.profiles.active=dev

# 4. 请求任意接口（如 curl "http://localhost:10086/activity/getNewsList"）

# 5. 验证 trace 已上报
curl "http://localhost:3200/api/search?tags=service.name%3Dfzuswimassociation" | jq .

# 6. 验证完成后清理
cd ../observability && docker compose down
```

Grafana 看板访问 `http://localhost:3000`，数据源已自动配好。

## 7. 注意事项

- **开关必须重启应用生效**（Java Agent 不支持运行时挂载），请在流量爬坡前完成切换。
- `OTEL_ENDPOINT` 不要写死 IP——临时服务器每次 IP 不同，务必通过环境变量传入。
- 战时临时服务器用按量计费实例，战后确认数据已留档再销毁。
- 生产机到临时服务器的 **4317 端口**需提前在两侧防火墙/安全组放行。
- Grafana 匿名只读模式仅适用于 3000 端口已按管理员 IP 收敛的场景；否则请关闭匿名访问并设置账号密码。
- 采样率旋钮：`OTEL_SAMPLE_RATE`（0~1），压测/排查用 1.0，常规高峰可降到 0.1~0.5 进一步省资源。
