# 后端项目说明

## 1. 项目概览

本项目是福州大学游泳协会的后端管理系统，基于Spring Boot框架开发，提供了完整的游泳协会管理功能。系统主要包括运动员管理、比赛管理、志愿者管理、新闻管理、
alumni管理等模块，为游泳协会的日常运营提供技术支持。

### 核心功能

- 运动员报名与管理
- 比赛信息发布与管理
- 志愿者招募与管理
- 新闻发布与管理
- 校友会管理
- 后台管理系统

### 技术栈

- **框架**：Spring Boot 3.0+
- **持久层**：MyBatis
- **数据库**：MySQL 8.0
- **缓存**：Redis 8.0.5
- **认证**：JWT
- **工具**：Hutool、PageHelper
- **部署**：Docker

## 2. 环境前置要求

### 必要环境

- **Java**：JDK 25+
- **Maven**：3.8+
- **MySQL**：8.0+
- **Redis**：8.0.5+
- **Docker**：20.10+

### 推荐开发工具

- **IDE**：IntelliJ IDEA 2025+
- **IDE**：Trae

### 插件配置(以IntelliJ IDEA为例)

- **Markdown Editor**: 预览文档
- **MybatisX**: 从mapper接口快速跳转到xml
- **gitee**: 码云，我们的项目在码云上，算是历史包袱^o^
- **Alibaba Java Coding Guidelines plugin support.(XenoAmess TPM)**: 开发规范
- **.ignore**: idea会忽略.gitignore文件，需要借助插件

## 3. 快速开始

详细的部署步骤请参考 [部署说明](../../04-部署/后端/README.md)。

### 本地开发环境搭建

1. **克隆项目**
   ```bash
   git clone git@gitee.com:murphy_955/fzu_swim_association_web.git
   git submodule update --init --recursive
   ```

2. **配置数据库**
    - 启动MySQL服务
    - 执行 `sql/init-db.sql` 初始化数据库结构
    - 执行 `sql/insert-test.sql` 导入测试数据

3. **配置Redis**
    - 启动Redis服务
    - 确保Redis端口为6379

4. **配置项目**
    - 修改 `application-dev.yaml` 中的数据库连接信息
    - 修改Redis连接信息
    - 修改`application.yaml`, 将`spring.profiles.active`设置为`dev`

5. **启动项目**
    - 运行 `Main.java` 主类
    - 项目默认运行在端口10086

## 4. 项目结构说明

```plaintext
backend/
├── src/
│   ├── main/
│   │   ├── java/com/fzuswimmingassociation/
│   │   │   ├── annotation/       # 自定义注解
│   │   │   ├── aspect/           # 切面实现
│   │   │   ├── config/           # 配置类
│   │   │   ├── controller/       # 控制器
│   │   │   ├── enm/              # 枚举类
│   │   │   ├── excel/            # Excel导出
│   │   │   ├── expection/        # 异常类
│   │   │   ├── filter/           # 过滤器
│   │   │   ├── handler/          # 处理器
│   │   │   ├── mappers/          # Mapper接口
│   │   │   ├── pojo/             # 数据模型
│   │   │   │   ├── dto/          # 数据传输对象
│   │   │   │   ├── po/           # 持久化对象
│   │   │   │   └── vo/           # 视图对象
│   │   │   ├── schedule/         # 定时任务
│   │   │   ├── service/          # 服务层
│   │   │   ├── strategy/         # 策略模式(登录验证)
│   │   │   ├── until/            # 工具类
│   │   │   └── validator/        # 验证器
│   │   └── resources/
│   │       ├── mappers/          # Mapper XML文件
│   │       ├── application.yaml  # 主配置文件
│   │       ├── application-dev.yaml  # 开发环境配置
│   │       ├── application-test.yaml # 测试环境配置
│   │       ├── application-prod.yaml # 生产环境配置
│   │       └── logback-spring.xml # 日志配置
│   └── test/                     # 测试代码
└── pom.xml                       # Maven依赖配置
```

### 核心模块说明

| 模块   | 主要职责     | 文件位置                                |
|------|----------|-------------------------------------|
| 控制器  | 处理HTTP请求 | controller/                         |
| 服务层  | 业务逻辑处理   | service/                            |
| 数据访问 | 数据库操作    | mappers/                            |
| 数据模型 | 数据结构定义   | pojo/                               |
| 配置管理 | 系统配置     | config/                             |
| 安全认证 | 权限控制     | annotation/, aspect/                |
| 缓存管理 | Redis操作  | schedule/, until/volunteer/         |
| 异常处理 | 全局异常处理   | handler/GlobalExceptionHandler.java |

## 5. 配置详解

### 主配置文件

- **application.yaml**：定义了项目的基本配置，包括环境激活、日志配置等

### 环境配置文件

- **application-dev.yaml**：开发环境配置，包含数据库连接、Redis连接、JWT配置等
- **application-test.yaml**：测试环境配置
- **application-prod.yaml**：生产环境配置

### 核心配置项

| 配置项                 | 说明        | 默认值                |
|---------------------|-----------|--------------------|
| spring.datasource   | 数据库连接配置   | localhost:3306     |
| spring.data.redis   | Redis连接配置 | 106.15.90.163:6379 |
| jwt.token           | JWT令牌配置   | 24小时过期             |
| server.port         | 服务器端口     | 10086              |
| flow-control        | 流量控制配置    | 每10秒最多2个请求(待调整)    |
| manager-control     | 管理员错误登录限制 | 三级限制策略             |
| my-thread-pool      | 自定义线程池配置  | 核心线程3个，最大5个        |
| news.hot-news-count | 热点新闻数量    | 100                |

## 6. 数据库说明

### MySQL数据库

#### 数据库结构

- **数据库名**：detail_db
- **用户**：root
- **密码**：123456a

#### 核心表结构

- **运动员表**：存储运动员基本信息
- **比赛表**：存储比赛信息
- **报名信息表**：存储运动员报名信息
- **志愿者表**：存储志愿者信息
- **新闻表**：存储新闻信息
- **管理员表**：存储管理员信息
- **校友会表**：存储校友会成员信息

#### 初始化脚本

- **init-db.sql**：创建数据库表结构
- **insert-test.sql**：插入测试数据
- **clear-db.sql**：清空数据库数据

### Redis缓存

#### 核心Key设计

| Key模式                                                      | 说明        | 示例                                   |
|------------------------------------------------------------|-----------|--------------------------------------|
| competition:id:{id}:activity_types:                        | 比赛允许的活动类型 | competition:id:1:activity_types:     |
| competition:register_count:{competitionId}{academicNumber} | 运动员报名次数   | competition:register_count:120250101 |
| competition:name:{id}                                      | 比赛名称      | competition:name:1                   |
| competition:{id}:status                                    | 比赛状态      | competition:1:status                 |
| manager:login:error:{username}                             | 管理员错误登录次数 | manager:login:error:admin            |
| news:hot:{count}                                           | 热点新闻      | news:hot:100                         |

#### 缓存策略

- **定时更新**：通过 `UpdateRedisCacheSchedule` 定时从数据库更新缓存
- **定时清理**：通过 `ClearRedisCacheSchedule` 定时清理过期缓存
- **缓存预热**：系统启动时预热热点数据

## 7. API 文档

详细的API文档请参考 [接口文档](../../03-接口/接口文档.md)。

## 8. 测试策略

### 测试类型

- **单元测试**：测试各个服务层方法
- **集成测试**：测试控制器与服务层的集成
- **并发测试**：测试系统在高并发场景下的性能
- **压力测试**：测试系统的极限处理能力

### 测试工具

- **JUnit 5**：单元测试框架
- **Postman**：API测试工具
- **Python脚本**：并发测试和压力测试

### 测试文件

- **test/java/com/fzuswimmingassociation/test/**：单元测试文件
- **test/java/com/fzuswimmingassociation/http/**：HTTP测试脚本
- **test/java/com/fzuswimmingassociation/script/**：并发测试脚本

## 9. 部署与运维

### 部署方式

- **Docker部署**：使用Docker容器化部署
- **环境变量**：通过环境变量配置不同环境的参数
- **日志管理**：使用logrotate工具配置日志轮转

### 运维监控

- **日志监控**：定期检查应用日志
- **性能监控**：监控系统响应时间和资源使用情况
- **安全监控**：监控异常登录和访问行为

### 故障处理

- **数据库故障**：使用主从复制和备份恢复
- **Redis故障**：使用持久化和备份恢复
- **应用故障**：使用Docker自动重启和健康检查

## 10. 联系人

- **姓名**：李泽聿
- **手机号**：13776528859
- **邮箱**：13776528859@163.com
