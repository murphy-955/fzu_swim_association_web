# 前端部署指南

本项目前端部分作为 Git 子模块（submodule）集成在 `frontend` 文件夹中。在进行前端构建和部署前，请确保已正确初始化并更新子模块。

## 环境要求

在开始之前，请确保您的开发环境中已安装以下工具：

- **Node.js**: 建议使用最新长期支持版 (LTS)
- **npm**: Node.js 自带的包管理工具
- **Python 3**: 用于运行样式检查脚本

## 部署步骤

### 1. 初始化子模块

如果您是第一次克隆本项目，或者 `frontend` 文件夹为空，请运行以下命令来初始化并同步前端子模块：

```bash
git submodule update --init --recursive
```

### 2. 执行构建脚本

您可以直接使用位于 `docs/部署/前端/build.sh` 的脚本进行构建，或者按照以下步骤手动执行。

构建脚本的主要流程如下：

1.  **样式变量检查**:
    运行 Python 脚本检查 CSS 变量，确保样式配置正确。
    ```bash
    python3 ./src/styles/report_css_variables.py
    ```
2.  **安装依赖**:
    使用 npm 安装项目所需的依赖包。
    ```bash
    npm install
    ```
3.  **项目构建**:
    执行构建命令生成生产环境产物。
    ```bash
    npm run build
    ```

> **注意**: 构建脚本应当在 `frontend` 根目录下执行。如果直接使用 `docs/部署/前端/build.sh`，请先将其拷贝至 `frontend` 目录。

### 3. 部署产物

构建完成后，生成的产物通常位于 `frontend/dist` 目录下。

若需将前端静态资源集成到后端服务中，请将 `dist` 目录下的所有内容拷贝至后端的静态资源目录：

```bash
cp -r frontend/dist/* backend/src/main/resources/static/
```

## 相关脚本

- **构建脚本**: `docs/部署/前端/build.sh`
- **样式检查**: `frontend/src/styles/report_css_variables.py`
