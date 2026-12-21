# certd + 腾讯云 EdgeOne + 阿里云 DNS 全自动证书续签踩坑记录

> **适用场景**：DNS 解析托管在阿里云，CDN/Edge 加速使用腾讯云 EdgeOne，通过 certd 实现 Let's Encrypt 证书自动申请与自动部署。
>
> **核心矛盾**：跨云厂商（阿里云 DNS + 腾讯云 EdgeOne）导致 certd 的权限配置、域名推断、API 调用链路异常复杂，官方文档对跨云场景覆盖不足。

---

## 一、整体架构

```
用户访问
    ↓ HTTPS
www.izuswimassociation3.top (CNAME)
    ↓
EdgeOne 边缘节点 (腾讯云) —— 证书部署目标
    ↓ 回源
源站 Nginx (腾讯云 CVM)
```

- **DNS 解析**：阿里云 DNSPod / 云解析 DNS
- **证书申请**：certd → Let's Encrypt DNS-01 验证 → 阿里云 DNS 自动添加 TXT 记录
- **证书部署**：certd → 腾讯云 SSL 证书中心 → EdgeOne 域名绑定

---

## 二、前置条件准备

### 2.1 阿里云 DNS（用于 certd 申请证书时的 DNS-01 验证）

| 项目               | 获取路径                              | 权限要求                  |
|------------------|-----------------------------------|-----------------------|
| AccessKey ID     | 阿里云 RAM 控制台 → 创建用户 → 复制 AccessKey | `AliyunDNSFullAccess` |
| AccessKey Secret | 同上，仅显示一次，务必保存                     | 同上                    |

**注意**：certd 的「证书申请」任务和「部署任务」使用两套完全不同的 AccessKey，不要混淆。

### 2.2 腾讯云 CAM（用于 certd 部署证书到 EdgeOne）

**强烈建议创建子账号，不要直接使用主账号密钥。**

创建路径：

```
腾讯云控制台 → 访问管理(CAM) → 用户 → 新建用户 → 自定义创建 → 可编程访问（启用 SecretId/SecretKey）
```

---

## 三、核心踩坑记录

### 坑 1：子账号权限策略反复缺失（最严重）

certd 的腾讯云 EO 插件在部署过程中会调用多个 API，但官方文档不会一次性告诉你全部需要的 Action。你会经历「报错 → 加权限 →
再报错 → 再加权限」的循环。

**最终可用策略 JSON（已验证通过）：**

```json
{
  "version": "2.0",
  "statement": [
    {
      "effect": "allow",
      "action": [
        "ssl:UploadCertificate",
        "ssl:DeleteCertificate",
        "ssl:DescribeCertificates",
        "ssl:DescribeCertificate",
        "ssl:DescribeCertificateDetail",
        "ssl:ModifyCertificatesExpiringNotificationSwitch",
        "teo:ModifyHostsCertificate",
        "teo:ModifyHostsCertificateByHosts",
        "teo:DescribeZones",
        "teo:DescribeAccelerationDomains"
      ],
      "resource": "*"
    }
  ]
}
```

**踩坑过程：**

| 轮次 | 报错信息                                                                                             | 缺失的 Action                                         | 说明                                            |
|----|--------------------------------------------------------------------------------------------------|----------------------------------------------------|-----------------------------------------------|
| 1  | `you are not authorized to perform operation (ssl:ModifyCertificatesExpiringNotificationSwitch)` | `ssl:ModifyCertificatesExpiringNotificationSwitch` | certd 上传证书后自动关闭到期通知，这个操作需要额外权限                |
| 2  | `查询不到指定域名或指定域名不属于该账号`                                                                            | 无，是域名推断错误                                          | certd 把 CNAME 目标 `eo.dnse0.com` 当成了部署域名（见坑 2） |
| 3  | `you are not authorized to perform operation (teo:DescribeAccelerationDomains)`                  | `teo:DescribeAccelerationDomains`                  | certd 下拉框加载加速域名列表时需要此权限                       |

**教训**：

- 不要试图精简权限，certd 的闭源插件内部会调用哪些 API 你无法预知。
- 策略语法选 **「策略语法」**（自定义），不要选预设策略，颗粒度太粗且不一定覆盖 EO 接口。
- `teo:CreateCertificate` 这个 Action **不存在**，不要加，会报策略语法错误。

---

### 坑 2：certd 自动推断域名错误（CNAME 污染）

**现象**：certd 部署日志中 `Hosts` 字段自动变成了 `www.izuswimassociation3.top.eo.dnse0.com`，导致 EdgeOne API
报「查询不到指定域名」。

**根因**：certd 的 EO 插件在部署前做了 DNS 解析，把 CNAME 记录值（`xxx.eo.dnse0.com`）误当成要部署的加速域名。

**解决**：

1. 在 certd 部署任务的「加速域名」下拉框中，**手动选择** `www.izuswimassociation3.top`（不带 `.eo.dnse0.com` 后缀）。
2. 如果下拉框因为权限问题（坑 1 第三轮）无法加载，先补充 `teo:DescribeAccelerationDomains` 权限，刷新后即可看到正确域名。
3. **不要**在 DNS 记录里把 CNAME 目标填到 certd 的域名配置中。

---

### 坑 3：站点 ID 自动获取为空

**现象**：certd 中「站点 ID」下拉框显示「获取数据成功，没有数据」。

**根因**：子账号默认没有查询站点列表的权限，且 EdgeOne 站点资源是主账号创建的，子账号即使加了权限也可能因资源级授权而看不到。

**解决**：

- 直接手动填写站点 ID，格式为 `zone-xxxxxxxxxx`。
- 获取路径：腾讯云 EdgeOne 控制台 → 站点列表 → 站点名称下方或概览页左上角复制。
- 不需要纠结自动获取，手动填写完全有效。

---

### 坑 4：证书名称不是域名

**现象**：不确定「证书名称」字段该填什么。

**说明**：这个字段是**自定义显示名称**，仅用于腾讯云 SSL 证书中心的列表展示，不影响浏览器验证。浏览器验证的是证书内部的
SAN（Subject Alternative Name）。

**建议格式**：`izuswim-www-20260701`（站点缩写 + 域名标识 + 日期），方便到期后区分新旧证书。

---

### 坑 5：Edge 浏览器缓存旧证书

**现象**：Chrome 显示安全，Edge 显示不安全；Edge 无痕模式显示安全。

**根因**：Edge 普通模式缓存了之前部署失败时返回的腾讯云默认共享证书（`*.cdn.myqcloud.com`）。

**清理步骤**：

1. `Win + R` → `inetcpl.cpl` → 「内容」→「清除 SSL 状态」。
2. Edge 地址栏输入 `edge://settings/content/all`，搜索域名并删除站点数据。
3. Edge 地址栏输入 `edge://net-internals/#hsts`，删除该域名的安全策略。
4. 任务管理器结束所有 Edge 进程后重启。

**教训**：证书部署成功后，务必用 `openssl s_client` 命令验证，不要完全依赖浏览器视觉反馈。

---

## 四、标准配置流程（正确顺序）

### Step 1：阿里云 DNS 授权（用于申请证书）

```
certd → 系统设置 → 授权管理 → 添加授权
  → 类型：阿里云
  → 名称：aliyun-dns
  → AccessKey ID / Secret：填写阿里云 RAM 子账号（权限 AliyunDNSFullAccess）
```

### Step 2：腾讯云 CAM 授权（用于部署证书）

```
腾讯云 CAM → 新建子账号 → 可编程访问
  → 关联策略（策略语法，粘贴上方最终 JSON）
  → 复制 SecretId / SecretKey

certd → 系统设置 → 授权管理 → 添加授权
  → 类型：腾讯云
  → 名称：tencent-eo
  → SecretId / SecretKey：填写上一步复制的密钥
```

### Step 3：创建 certd 流水线

**任务 1：申请证书**

```
任务类型：申请证书
域名：*.izuswimassociation3.top, izuswimassociation3.top
验证方式：DNS-01
DNS 服务商：阿里云
Access 提供者：aliyun-dns
```

**任务 2：部署到腾讯云 EO**

```
任务类型：部署到腾讯云 EO
域名证书：选择前置任务输出
Access 提供者：tencent-eo
站点 ID：zone-3rtg2hsutvf6（手动填写）
加速域名：www.izuswimassociation3.top（手动选择，不要选带 eo.dnse0.com 的）
证书名称：izuswim-www-20260701（自定义）
```

**任务 3：定时触发**

```
触发器：定时任务
Cron：0 0 3 * * *（每天凌晨 3 点检查）
```

### Step 4：验证

```bash
# 验证证书 SAN 是否正确
echo | openssl s_client -servername www.izuswimassociation3.top   -connect www.izuswimassociation3.top:443 2>/dev/null   | openssl x509 -noout -text | grep "DNS:"

# 预期输出包含：
# DNS:*.izuswimassociation3.top, DNS:izuswimassociation3.top
```

---

## 五、跨云厂商的核心矛盾总结

| 矛盾点             | 表现                     | 应对                            |
|-----------------|------------------------|-------------------------------|
| DNS 与 CDN 分属不同云 | certd 需要两套独立 AccessKey | 分别创建授权，不要混用                   |
| 腾讯云 API 权限颗粒度细  | 需要反复补充 Action          | 一次性使用完整策略 JSON，不要精简           |
| certd 插件闭源      | 无法预知内部调用了哪些 API        | 根据报错日志逐个补充权限                  |
| certd 自动推断域名    | 读取 CNAME 目标而非证书域名      | 手动选择/填写加速域名，覆盖自动推断            |
| 浏览器缓存旧证书        | 部署成功后仍显示不安全            | 以 `openssl` 命令验证为准，浏览器缓存需手动清理 |

---

## 六、附录

### 6.1 最终版腾讯云 CAM 策略 JSON

```json
{
  "version": "2.0",
  "statement": [
    {
      "effect": "allow",
      "action": [
        "ssl:UploadCertificate",
        "ssl:DeleteCertificate",
        "ssl:DescribeCertificates",
        "ssl:DescribeCertificate",
        "ssl:DescribeCertificateDetail",
        "ssl:ModifyCertificatesExpiringNotificationSwitch",
        "teo:ModifyHostsCertificate",
        "teo:ModifyHostsCertificateByHosts",
        "teo:DescribeZones",
        "teo:DescribeAccelerationDomains"
      ],
      "resource": "*"
    }
  ]
}
```

### 6.2 快速诊断命令

```bash
# 查看当前返回的证书 SAN（判断证书是否已生效）
echo | openssl s_client -servername www.izuswimassociation3.top   -connect www.izuswimassociation3.top:443 2>/dev/null   | openssl x509 -noout -text | grep "DNS:"

# 查看证书有效期和颁发者
echo | openssl s_client -servername www.izuswimassociation3.top   -connect www.izuswimassociation3.top:443 2>/dev/null   | openssl x509 -noout -subject -issuer -dates

# 测试腾讯云 API 连通性
curl -I https://ssl.tencentcloudapi.com
curl -I https://teo.tencentcloudapi.com
```

### 6.3 相关控制台地址

- 阿里云 RAM / AccessKey：[https://ram.console.aliyun.com](https://ram.console.aliyun.com)
- 腾讯云 CAM / 策略：[https://console.cloud.tencent.com/cam/policy](https://console.cloud.tencent.com/cam/policy)
- 腾讯云 EdgeOne：[https://console.cloud.tencent.com/edgeone](https://console.cloud.tencent.com/edgeone)
- 腾讯云 SSL 证书中心：[https://console.cloud.tencent.com/ssl](https://console.cloud.tencent.com/ssl)

---

> **文档版本**：2026-07-01  
> **适用 certd 版本**：1.38.x  
> **适用场景**：阿里云 DNS + 腾讯云 EdgeOne + Let's Encrypt 通配符证书自动续签
