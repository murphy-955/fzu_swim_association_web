# 部署说明

## 1. 建立ssh链接

```shell
ssh-keygen -t ed25519 -C "zeyulifzu@42.192.59.16"
```

```shell
mkdir -p ~/.ssh
echo "生成的公钥" >> ~/.ssh/authorized_keys
echo 700 ~/.ssh
echo 600 ~/.ssh/authorized_keys
```

即可免密登录了

## 2. 安装docker

```shell
# 一键安装
curl -fsSL https://get.docker.com | bash -s docker --mirror Aliyun
# 配置镜像源
sudo mkdir -p /etc/docker
sudo vim /etc/docker/daemon.json
{
   "registry-mirrors": ["https://mirror.ccs.tencentyun.com"]
}

# 重启docker
sudo systemctl daemon-reload
sudo systemctl restart docker
# 验证
sudo docker info | grep -A 10 "Registry Mirrors"
# 尝试
sudo docker pull hello-world
sudo docker run hello-world
```

## docker安装mysql

```shell
sudo docker pull mysql:8.0

sudo docker run -d \
  --name mysql-server \
  --restart=always \
  --network=bridge \
  -p 3306:3306 \
  -p 33060:33060 \
  -e MYSQL_ROOT_PASSWORD=RootPassword123! \
  -e MYSQL_DATABASE=default_db \
  -e MYSQL_USER=zeyulifzu \
  -e MYSQL_PASSWORD=fzu20251202swim \
  -e TZ=Asia/Shanghai \
  -v /home/zeyulifzu/mysql/conf:/etc/mysql/conf.d \
  -v /home/zeyulifzu/mysql/data:/var/lib/mysql \
  -v /home/zeyulifzu/mysql/logs:/var/log/mysql \
  -v /home/zeyulifzu/mysql/backup:/backup \
  mysql:8.0  \
  --character-set-server=utf8mb4 \
  --collation-server=utf8mb4_unicode_ci \
  --default-authentication-plugin=mysql_native_password
  
# 进MySQL

mysql -h 127.0.0.1 -P 3306 -u root -p RootPassword123!
# 创建用户
DROP USER IF EXISTS 'zeyulifzu'@'%';
CREATE USER 'zeyuli'@'%' IDENTIFIED BY 'fzu20251202swim';
GRANT ALL PRIVILEGES ON *.* TO 'zeyulifzu'@'%' WITH GRANT OPTION;
GRANT ALL PRIVILEGES ON detail_db.* TO 'zeyuli'@'%';
FLUSH PRIVILEGES;
```

## docker安装redis

```shell
docker pull redis:8.0.5
mkdir -p ~/redis/conf ~/redis/data ~/redis/logs
curl -o ~/redis/conf/redis.conf https://raw.githubusercontent.com/redis/redis/8.0/redis.conf
# 修改redis.conf
appendonly yes
save 900 1        # 900秒内至少有1个key发生变化时保存
save 300 10       # 300秒内至少有10个key发生变化时保存  
save 60 10000     # 60秒内至少有10000个key发生变化时保存
aof-use-rdb-preamble yes
maxmemory 700mb
maxmemory-policy volatile-lru
protected-mode no
bind 127.0.0.1

sudo docker run -d \
  --name redis-server \
  --restart unless-stopped \
  --network host \
  -v ~/redis/conf/redis.conf:/usr/local/etc/redis/redis.conf:ro \
  -v ~/redis/data:/data \
  -v ~/redis/logs:/logs \
  redis:8.0.5 \
  redis-server /usr/local/etc/redis/redis.conf
  
# 安装 Redis 客户端工具
sudo apt update && sudo apt install -y redis-tools
```

## 安装jdk25

```shell
# 1. 更新软件包列表
sudo apt update

# 2. 安装 OpenJDK 25 JDK（完整开发套件）
sudo apt install openjdk-25-jdk
```

## 安装maven

```shell
sudo apt update
sudo apt install maven -y
sudo vim settings.xml 
```

添加以下内容

```xml
<!--  配置本地仓库路径  -->
<localRepository>xx/xx/xx/maven/repository</localRepository>
<mirrors>
<!--  镜像配置  -->

<mirror>
    <id>aliyunmaven</id>
    <mirrorOf>*</mirrorOf>
    <name>阿里云公共仓库</name>
    <url>https://maven.aliyun.com/repository/public</url>
</mirror>
</mirrors>
<profiles>
<!--    配置jdk版本 -->
    <profile>
        <id>jdk-5</id>
        <activation>
            <activeByDefault>true</activeByDefault>
        </activation>
        <properties>
            <maven.compiler.source>25</maven.compiler.source>
            <maven.compiler.target>25</maven.compiler.target>
            <maven.compiler.release>25</maven.compiler.release>
        </properties>
    </profile>
</profiles>
```

## 安装git

```shell
sudo apt update && sudo apt install git -y
git config --global user.name "murphy_955"
git config --global user.email "13776528859@163.com"
ssh-keygen -t ed25519 -C "13776528859@163.com@izuswimassociation3.top" 
# 扣到gitee上
cat ~/.ssh/id_ed25519.pub 

# 测试
ssh -T git@gitee.com 

# 把我们的项目clone过来
git clone git@gitee.com:murphy_955/fzu_swim_association_web.git
git submodule update --init --recursive
```

- pull项目
```shell
git pull origin master 
git submodule update --remote frontend
```

## 使用logrotate工具，配置日志轮转

```shell
sudo tee /etc/logrotate.d/fzu-swim-app << 'EOF'
/home/zeyulifzu/app-logs/app.log {
    su zeyulifzu zeyulifzu
    weekly
    rotate 4
    compress
    delaycompress
    missingok
    notifempty
    copytruncate
    dateext
    dateformat -%Y%m%d
}
EOF

# 验证
sudo logrotate -d /etc/logrotate.d/fzu-swim-app
```
## docker安装nginx

```shell
sudo docker pull nginx

mkdir -p ~/nginx/conf.d
mkdir -p ~/nginx/logs

# 创建反向代理配置
cat > ~/nginx/conf.d/default.conf << 'EOF'
# HTTP: 80端口强制重定向到HTTPS
server {
    listen 80;
    server_name izuswimassociation3.top;
    return 301 https://$server_name$request_uri;
}

# HTTPS: 443端口（HTTP/2 + HTTP/3）
server {
    # TCP
    listen 443 ssl;
    # UDP (QUIC)
    listen 443 quic reuseport;

    # 关键：nginx 1.25+ 使用这个指令开启 HTTP/2
    http2 on;

    server_name izuswimassociation3.top;

    ssl_certificate /home/zeyulifzu/certd/data/fullchain.pem;
    ssl_certificate_key /home/zeyulifzu/certd/data/cert.key;
    ssl_protocols TLSv1.2 TLSv1.3;
    ssl_ciphers ECDHE-ECDSA-AES128-GCM-SHA256:ECDHE-RSA-AES128-GCM-SHA256:ECDHE-ECDSA-AES256-GCM-SHA384:ECDHE-RSA-AES256-GCM-SHA384;
    ssl_prefer_server_ciphers on;
    ssl_session_cache shared:SSL:10m;
    ssl_session_timeout 1d;

    # HTTP/3 头部（关键）
    add_header Alt-Svc 'h3=":443"; ma=86400' always;
    add_header x-http3 "enabled" always;

    # 日志
    access_log /var/log/nginx/access.log;
    error_log /var/log/nginx/error.log;

    location / {
        proxy_pass http://172.17.0.1:8848;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_connect_timeout 300s;
        proxy_send_timeout 300s;
        proxy_read_timeout 300s;
    }

    location ~* \.(jpg|jpeg|png|gif|ico|css|js)$ {
        proxy_pass http://172.17.0.1:8848;
        expires 7d;
        add_header Cache-Control "public, no-transform";
    }

    # 引入 IP 黑名单（必须在 http 块内）
    include /etc/nginx/blackips/*.conf;
}
EOF

sudo docker run -d \
  --name nginx-proxy \
  --restart always \
  -p 80:80 \
  -p 443:443/tcp \
  -p 443:443/udp \
  -v ~/nginx/conf.d:/etc/nginx/conf.d \
  -v ~/nginx/logs:/var/log/nginx \
  -v ~/nginx/blackips:/etc/nginx/blackips \
  -v /home/zeyulifzu/certd/data:/home/zeyulifzu/certd/data:ro \
  nginx
```

你可以在`~/nginx/blackips`下创建黑名单文件，格式为：`deny ip/网段`

## ssl证书

参考[certd](https://gitee.com/certd/certd)的docker部署

```shell
# 随便创建一个目录
mkdir certd
# 进入目录
cd certd
# 下载docker-compose.yaml文件，或者手动下载放到certd目录下
wget https://gitee.com/certd/certd/raw/v2/docker/run/docker-compose.yaml

# 可以根据需要修改里面的配置
# 1.修改镜像版本号【可选】
# 2.配置数据保存路径【可选】
# 3.修改端口号【可选】
cat > ~/certd/docker-compose.yaml << 'EOF'
# version: '3.3' # 兼容旧版docker-compose
services:
  certd:
    # 镜像                                                  #  ↓↓↓↓↓ ---- 镜像版本号，建议改成固定版本号,例如：certd:1.29.0
    image: registry.cn-shenzhen.aliyuncs.com/handsfree/certd:1.38.5
    # image: ghcr.io/certd/certd:latest                    #   --------- 如果 报镜像not found，可以尝试其他镜像源
    # image: greper/certd:latest
    container_name: certd # 容器名
    restart: unless-stopped # 自动重启
    volumes:
      #   ↓↓↓↓↓ -------------------------------------------------------- 数据库以及证书存储路径,默认存在宿主机的/data/certd/目录下，【您需要定时备份此目录，以保障数据容灾】
      - /data/certd:/app/data # 只要修改冒号前面的，冒号后面的/app/data切记切记不要动
      - /home/zeyulifzu/certd/data:/home/zeyulifzu/certd/data
      #- /volume1/docker/certd:/app/data:delegated  #群晖使用这个配置
      #   ↓↓↓↓↓ -------------------------------------------------------- 如果走时不准，考虑挂载localtime文件
      #- /etc/localtime:/etc/localtime
      #- /etc/timezone:/etc/timezone
    ports: # 端口映射
      #  ↓↓↓↓ ---------------------------------------------------------- 如果端口有冲突，可以修改第一个7001为其他不冲突的端口号，第二个7001不要动
      - "7001:7001"
      #  ↓↓↓↓ ---------------------------------------------------------- https端口，可以根据实际情况，是否暴露该端口
      - "7002:7002"
    #↓↓↓↓ -------------------------------------------------------------- 如果出现getaddrinfo EAI_AGAIN 或 getaddrinfo ENOTFOUND 错误，可以尝试设置dns
#    dns:
#      - 223.5.5.5      # 阿里云公共dns
#      - 223.6.6.6
#       # ↓↓↓↓ --------------------------------------------------------- 如果你服务器在腾讯云，可以用这个替换上面阿里云的公共dns
#      - 119.29.29.29  # 腾讯云公共dns
#      - 182.254.116.116
#       # ↓↓↓↓ --------------------------------------------------------- 如果你服务器部署在国外，可以用这个替换上面阿里云的公共dns
#      - 8.8.8.8       # 谷歌公共dns
#      - 8.8.4.4
#    extra_hosts:
#        # ↓↓↓↓ -------------------------------------------------------- 这里可以配置自定义hosts，外网域名可以指向本地局域网ip地址
#      - "localdomain.com:192.168.1.3"
#        #         ↓↓↓↓ ------------------------------------------------ 直接使用主机的网络，如果网络问题实在找不到原因，可以尝试打开此参数
#    network_mode: host
    labels:
      com.centurylinklabs.watchtower.enable: "true"
#    ↓↓↓↓ -------------------------------------------------------------- 启用ipv6网络，还需要把下面networks的注释放开
#    networks:
#      - ip6net
    environment:
#             ↓↓↓↓ ----------------------------------------------------- 使用上海东八时区
      - TZ=Asia/Shanghai
#     设置环境变量即可自定义certd配置
#     配置项见： packages/ui/certd-server/src/config/config.default.ts
#     配置规则： certd_ + 配置项, 点号用_代替
#                                    #↓↓↓↓ ----------------------------- 如果忘记管理员密码，可以设置为true，docker compose up -d 重建容器之后，管理员密码将改成123456，然后请及时修改回false
      - certd_system_resetAdminPasswd=false
                        # ↓↓↓ 要使用ipv6，将此配置修改为::
      - certd_koa_hostname=0.0.0.0

      # 使用mysql数据库，需要提前创建数据库 charset=utf8mb4, collation=utf8mb4_bin
      - certd_flyway_scriptDir=./db/migration-mysql                     # 升级脚本目录 【照抄】
      - certd_typeorm_dataSource_default_type=mysql                     # 数据库类型， 或者 mariadb
      - certd_typeorm_dataSource_default_host=172.17.0.1               # 数据库地址
      - certd_typeorm_dataSource_default_port=3306                      # 数据库端口
      - certd_typeorm_dataSource_default_username=zeyuli                  # 用户名
      - certd_typeorm_dataSource_default_password=fzu20251202swim            # 密码
      - certd_typeorm_dataSource_default_database=certd                 # 数据库名

#     默认使用sqlite文件数据库，如果需要使用其他数据库，请设置以下环境变量
#     注意： 选定使用一种数据库之后，不支持更换数据库。
#     数据库迁移方法：1、使用新数据库重新部署一套，然后将旧数据同步过去，注意flyway_history表的数据不要同步
#                                    #↓↓↓↓ ----------------------------- 使用postgresql数据库，需要提前创建数据库
#      - certd_flyway_scriptDir=./db/migration-pg                        # 升级脚本目录
#      - certd_typeorm_dataSource_default_type=postgres                  # 数据库类型
#      - certd_typeorm_dataSource_default_host=localhost                 # 数据库地址
#      - certd_typeorm_dataSource_default_port=5433                      # 数据库端口
#      - certd_typeorm_dataSource_default_username=postgres              # 用户名
#      - certd_typeorm_dataSource_default_password=yourpasswd            # 密码
#      - certd_typeorm_dataSource_default_database=certd                 # 数据库名

#                                    #↓↓↓↓ ----------------------------- 使用mysql数据库，需要提前创建数据库 charset=utf8mb4, collation=utf8mb4_bin
#      - certd_flyway_scriptDir=./db/migration-mysql                     # 升级脚本目录
#      - certd_typeorm_dataSource_default_type=mysql                     # 数据库类型， 或者 mariadb
#      - certd_typeorm_dataSource_default_host=localhost                 # 数据库地址
#      - certd_typeorm_dataSource_default_port=3306                      # 数据库端口
#      - certd_typeorm_dataSource_default_username=root                  # 用户名
#      - certd_typeorm_dataSource_default_password=yourpasswd            # 密码
#      - certd_typeorm_dataSource_default_database=certd                 # 数据库名

#         ↓↓↓↓ ---------------------------------------------------------  自动升级，上面certd的版本号要保持为latest
#  certd-updater:  # 添加 Watchtower 服务
#    image: containrrr/watchtower:latest
#    container_name: certd-updater
#    restart: unless-stopped
#    volumes:
#      - /var/run/docker.sock:/var/run/docker.sock
#    # 配置 自动更新
#    environment:
#      - WATCHTOWER_CLEANUP=true            # 自动清理旧版本容器
#      - WATCHTOWER_INCLUDE_STOPPED=false   # 不更新已停止的容器
#      - WATCHTOWER_LABEL_ENABLE=true       # 根据容器标签进行更新
#      - WATCHTOWER_POLL_INTERVAL=600       # 每 10 分钟检查一次更新


#    ↓↓↓↓ -------------------------------------------------------------- 启用ipv6网络，还需要把上面networks的注释放开
#networks:
#  ip6net:
#    enable_ipv6: true
#    ipam:
#      config:
#        - subnet: 2001:db8::/64
EOF
# 启动certd
docker compose up -d
```

**注意：** 在完成流水线配置后一定要记得从docker容器上把ssl的证书映射到宿主机，然后把证书复制到nginx的ssl目录下，并重启nginx

**证书过期后：**

```shell
cd /home/zeyulifzu/certd/data/

# 删除损坏文件
sudo tee fullchain.pem\chain.pem\privkey.pem << EOF
从网站上扣下来的证书
xxxxxxxxx
EOF
```
```
# 然后重启nginx
sudo docker restart nginx-proxy
```