CREATE DATABASE IF NOT EXISTS detail_db;
USE detail_db;

CREATE TABLE IF NOT EXISTS news
(
    id           INT(11) AUTO_INCREMENT PRIMARY KEY,
    title        VARCHAR(255) NOT NULL,
    content      JSON         NOT NULL,
    view         INT(11)      NOT NULL DEFAULT 0,
    type         VARCHAR(20)  NOT NULL,
    publish_time DATETIME     NOT NULL,
    deleted      BOOLEAN               DEFAULT false
) ENGINE = InnoDB
  charset = utf8mb4;

# =====================================================================================

USE detail_db;

CREATE TABLE IF NOT EXISTS alumnus
(
    id                INT(11)     NOT NULL AUTO_INCREMENT PRIMARY KEY,
    name              VARCHAR(20) NOT NULL UNIQUE,
    age               INT(11)     NOT NULL,
    grade             VARCHAR(10) NOT NULL,
    img_url           VARCHAR(400),
    introduction      TEXT        NOT NULL,
    whether_in_school BOOLEAN DEFAULT FALSE,
    password          VARCHAR(255)
) ENGINE = InnoDB
  charset = utf8mb4;

ALTER TABLE alumnus
    MODIFY password VARCHAR(255);

ALTER TABLE alumnus
    DROP INDEX name;

CREATE TABLE IF NOT EXISTS alumnus_contract
(
    id                   INT(11) PRIMARY KEY AUTO_INCREMENT COMMENT '主键',
    contract_name        VARCHAR(20) COMMENT '甲方合同的姓名',
    identity_number      CHAR(18) COMMENT '合同的身份证号码',
    address              VARCHAR(63) COMMENT '合同的甲方联系地址',
    address_for_service  VARCHAR(63) COMMENT '合同的甲方送达地址',
    contact              VARCHAR(20) COMMENT '合同的甲方联系人',
    contact_phone        CHAR(11) COMMENT '合同的甲方联系人电话',
    signing_address      VARCHAR(63) COMMENT '合同的甲方签订地址',
    consent_name         VARCHAR(20) COMMENT '甲方同意书姓名',
    is_signing_contract  BOOLEAN DEFAULT FALSE COMMENT '甲方是否签订了合同',
    is_withdraw_contract BOOLEAN DEFAULT FALSE COMMENT '甲方是否撤销合同',
    is_signing_consent   BOOLEAN DEFAULT FALSE COMMENT '甲方是否签署了同意书',
    is_withdraw_consent  BOOLEAN DEFAULT FALSE COMMENT '甲方是否撤销同意书'
) ENGINE = InnoDB,
  CHARSET = utf8mb4;

ALTER TABLE alumnus_contract
    ADD COLUMN phone CHAR(11) COMMENT '手机号';

-- 为 alumnus_contract 表的 id 创建外键，关联到 alumnus 表的 id
ALTER TABLE alumnus_contract
    ADD CONSTRAINT fk_alumnus_contract_alumnus_id
        FOREIGN KEY (id) REFERENCES alumnus (id)
            ON
                DELETE CASCADE
            ON
                UPDATE CASCADE;

CREATE TABLE alumnus_signature
(
    id                INT(11)     NOT NULL AUTO_INCREMENT COMMENT '主键，自增',
    alumnus_id        INT(11)     NOT NULL COMMENT '校友ID，关联 alumnus 表的 id',
    signature_type    VARCHAR(10) NOT NULL COMMENT '签名类型：CONTRACT-合同签名，CONSENT-同意书签名',
    signature_content TEXT        NOT NULL COMMENT 'SVG 格式的矢量签名内容，以 XML 文本形式存储',
    signature_hash    CHAR(128)   NOT NULL COMMENT '签名内容的 ·，用于校验完整性',
    uuid              CHAR(36)    NOT NULL UNIQUE COMMENT '唯一标识符（UUID），用于生成访问 URL',
    created_at        TIMESTAMP   NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '记录创建时间',
    PRIMARY KEY (id),
    UNIQUE KEY uk_alumnus_type (alumnus_id, signature_type) COMMENT '联合唯一约束，确保每个校友的每种签名类型只有一条记录',
    FOREIGN KEY (alumnus_id) REFERENCES alumnus (id) ON DELETE CASCADE ON UPDATE CASCADE
) ENGINE = InnoDB
  DEFAULT CHARSET = utf8mb4 COMMENT ='甲方签名信息表';

CREATE TABLE IF NOT EXISTS alumnus_discussion
(
    id          INT(11)   NOT NULL AUTO_INCREMENT PRIMARY KEY,
    content     TEXT(200) NOT NULL,
    create_time DATETIME  NOT NULL DEFAULT NOW(),
    discuss_id  INT(11)   NOT NULL,
    alumnus_id  INT(11)   NOT NULL
) ENGINE = InnoDB
  charset = utf8mb4;

USE detail_db;
CREATE TABLE IF NOT EXISTS leader
(
    id           INT(11)      NOT NULL AUTO_INCREMENT PRIMARY KEY,
    name         VARCHAR(20)  NOT NULL UNIQUE,
    age          INT(11)      NOT NULL,
    img_url      VARCHAR(400),
    introduction TEXT         NOT NULL,
    position     VARCHAR(200) NOT NULL
) ENGINE = InnoDB
  charset = utf8mb4;

USE detail_db;
CREATE TABLE IF NOT EXISTS manager
(
    id        INT(11)     NOT NULL AUTO_INCREMENT PRIMARY KEY,
    user_name VARCHAR(20) NOT NULL,
    password  VARCHAR(64) NOT NULL
) ENGINE = InnoDB,
  charset = utf8mb4;

CREATE TABLE IF NOT EXISTS competitions
(
    competition_id          CHAR(32) PRIMARY KEY COMMENT '比赛ID',
    competition_name        VARCHAR(255) NOT NULL COMMENT '比赛名称',
    start_time              DATETIME     NOT NULL COMMENT '比赛开始时间',
    end_time                DATETIME     NOT NULL COMMENT '比赛结束时间',
    allowed_events          TEXT         NOT NULL COMMENT '比赛项目枚举用&&拼接',
    allowed_colleges        TEXT         NOT NULL COMMENT '比赛allowed_colleges枚举用&&拼接',
    college_activity_limit  INT                   DEFAULT 2 COMMENT '每个学院活动限制',
    athlete_activity_limit  INT                   DEFAULT 2 COMMENT '每个运动员活动限制',
    same_activity_max_limit INT                   DEFAULT 2 COMMENT '同项目同运动员活动限制',
    leader_phone            CHAR(11)     NOT NULL COMMENT '负责人手机号',
    status                  VARCHAR(30)  NOT NULL DEFAULT 'REGISTRATION_IN' COMMENT '比赛状态枚举'
) ENGINE = InnoDB,
  charset = utf8mb4;

CREATE TABLE IF NOT EXISTS athlete
(
    id             INT AUTO_INCREMENT PRIMARY KEY COMMENT '主键',
    competition_id CHAR(32)     NOT NULL COMMENT '所属比赛ID',
    name           VARCHAR(30)  NOT NULL COMMENT '姓名',
    student_number CHAR(10)     NOT NULL COMMENT '学号',
    college        VARCHAR(255) NOT NULL COMMENT '学院枚举',
    create_time    DATETIME DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
    update_time    DATETIME DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP COMMENT '更新时间',
    UNIQUE KEY uk_competition_student (competition_id, student_number),
    CONSTRAINT fk_athlete_competition FOREIGN KEY (competition_id)
        REFERENCES competitions (competition_id) ON DELETE CASCADE ON UPDATE CASCADE
) ENGINE = InnoDB
  CHARSET = utf8mb4 COMMENT ='比赛运动员名单表';

CREATE TABLE IF NOT EXISTS competition_achievement
(
    id                INT PRIMARY KEY AUTO_INCREMENT COMMENT '主键',
    status            VARCHAR(50) DEFAULT 'REGISTRATION_IN' COMMENT '比赛状态',
    competition_id    CHAR(32)    NOT NULL COMMENT '比赛id',
    date              DATE        NOT NULL COMMENT '比赛日期',
    time              VARCHAR(15) NOT NULL COMMENT '比赛时间',
    event             CHAR(100)   NOT NULL COMMENT '项目',
    marked            INT         NOT NULL COMMENT '比赛项目编号',
    competition_group CHAR(1)     NOT NULL COMMENT '运动员所属项目组别',
    name              VARCHAR(30) NOT NULL COMMENT '运动员名称',
    student_number    CHAR(10)    NOT NULL COMMENT '运动员学号',
    college           VARCHAR(255) COMMENT '所属学院',
    road              INT         NOT NULL COMMENT '道次',
    athlete_group     INT         NOT NULL COMMENT '运动员组别',
    foul_or_not       BOOLEAN     DEFAULT FALSE COMMENT '是否犯规',
    achievement       DOUBLE      DEFAULT 0 COMMENT '成绩',
    INDEX idx_competition_id_event_group (competition_id, event, competition_group)
) ENGINE = InnoDB
  CHARSET = utf8mb4;

CREATE TABLE IF NOT EXISTS foul_detail
(
    id               INT PRIMARY KEY AUTO_INCREMENT COMMENT '主键',
    achievement_id   INT NOT NULL COMMENT '对应成绩记录id',
    foul_reason      VARCHAR(100) DEFAULT 'OTHER' COMMENT '犯规原因枚举',
    foul_description VARCHAR(200) COMMENT '犯规描述',
    INDEX idx_achievement_id (achievement_id)
) ENGINE = InnoDB
  CHARSET = utf8mb4;

ALTER TABLE foul_detail
    ADD CONSTRAINT fk_foul_achievement
        FOREIGN KEY (achievement_id) REFERENCES competition_achievement (id)
            ON DELETE CASCADE
            ON UPDATE CASCADE;

CREATE TABLE IF NOT EXISTS competition_volunteer
(
    id             INT AUTO_INCREMENT PRIMARY KEY COMMENT '主键',
    competition_id CHAR(32)    NOT NULL COMMENT '比赛ID',
    name           VARCHAR(20) NOT NULL COMMENT '志愿者姓名',
    student_number CHAR(10)    NOT NULL COMMENT '志愿者学号',
    position       VARCHAR(50) NOT NULL COMMENT '志愿者位置枚举',
    password       VARCHAR(64) NOT NULL COMMENT '志愿者密码',
    road           TINYINT
) ENGINE = InnoDB
  CHARSET = utf8mb4;

# =====================================================================================
# 趣味运动会
# =====================================================================================

CREATE TABLE IF NOT EXISTS fun_games
(
    id             BIGINT AUTO_INCREMENT PRIMARY KEY COMMENT '主键',
    competition_id CHAR(32)     NOT NULL UNIQUE COMMENT '赛事业务ID（UUID）',
    game_name      VARCHAR(255) NOT NULL COMMENT '活动名称',
    start_time     DATETIME COMMENT '开始时间',
    end_time       DATETIME COMMENT '结束时间',
    status         VARCHAR(30)  NOT NULL DEFAULT 'REGISTRATION_IN' COMMENT '状态：报名中/进行中/已结束',
    is_deleted     TINYINT               DEFAULT 0 COMMENT '软删除标记',
    create_time    DATETIME              DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
    update_time    DATETIME              DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP COMMENT '更新时间',
    INDEX idx_status (status)
) ENGINE = InnoDB
  CHARSET = utf8mb4 COMMENT ='趣味运动会活动主表';

CREATE TABLE IF NOT EXISTS fun_game_events
(
    id             BIGINT AUTO_INCREMENT PRIMARY KEY COMMENT '主键',
    competition_id CHAR(32)     NOT NULL COMMENT '所属活动',
    event_name     VARCHAR(255) NOT NULL COMMENT '项目名称',
    rules          TEXT COMMENT '项目规则描述',
    unit           VARCHAR(50) COMMENT '成绩单位（秒/米/次等）',
    sort_direction TINYINT  DEFAULT 0 COMMENT '排名方向：0-升序（越小越好），1-降序（越大越好）',
    sort_order     INT      DEFAULT 0 COMMENT '项目展示排序',
    create_time    DATETIME DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
    INDEX idx_competition_id (competition_id),
    FOREIGN KEY (competition_id) REFERENCES fun_games (competition_id)
) ENGINE = InnoDB
  CHARSET = utf8mb4 COMMENT ='趣味运动会项目表';

CREATE TABLE IF NOT EXISTS fun_game_teams
(
    id             BIGINT AUTO_INCREMENT PRIMARY KEY COMMENT '主键',
    competition_id CHAR(32)     NOT NULL COMMENT '所属活动',
    event_id       BIGINT       NOT NULL COMMENT '所属项目',
    college        VARCHAR(100) NOT NULL COMMENT '报名学院',
    team_name      VARCHAR(255)          COMMENT '队伍自定义名称（为空时前端默认展示 college）',
    road           INT COMMENT '道次/编号（比赛前统一分配）',
    round          TINYINT      NOT NULL DEFAULT 1 COMMENT '轮次',
    create_time    DATETIME DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
    UNIQUE KEY uk_game_event_college_round (competition_id, event_id, college, round),
    INDEX idx_event_id_road (event_id, road),
    FOREIGN KEY (competition_id) REFERENCES fun_games (competition_id),
    FOREIGN KEY (event_id) REFERENCES fun_game_events (id)
) ENGINE = InnoDB
  CHARSET = utf8mb4 COMMENT ='趣味运动会参赛队伍表';

CREATE TABLE IF NOT EXISTS fun_game_team_members
(
    id             BIGINT AUTO_INCREMENT PRIMARY KEY COMMENT '主键',
    team_id        BIGINT       NOT NULL COMMENT '所属队伍',
    name           VARCHAR(100) NOT NULL COMMENT '姓名',
    student_number VARCHAR(50)  NOT NULL COMMENT '学号',
    college        VARCHAR(100) NOT NULL COMMENT '学院',
    create_time    DATETIME DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
    INDEX idx_team_id (team_id),
    FOREIGN KEY (team_id) REFERENCES fun_game_teams (id) ON DELETE CASCADE
) ENGINE = InnoDB
  CHARSET = utf8mb4 COMMENT ='趣味运动会队员表';

CREATE TABLE IF NOT EXISTS fun_game_results
(
    id             BIGINT AUTO_INCREMENT PRIMARY KEY COMMENT '主键',
    competition_id CHAR(32) NOT NULL COMMENT '所属活动',
    event_id       BIGINT   NOT NULL COMMENT '所属项目',
    team_id        BIGINT   NOT NULL COMMENT '参赛队伍',
    road           INT      NOT NULL COMMENT '道次',
    round          TINYINT  DEFAULT 1 COMMENT '比赛轮次：1-第一轮/预赛，2-第二轮/半决赛，3-第三轮/决赛',
    raw_score      DECIMAL(10, 2) COMMENT '原始成绩数值',
    ranking        INT COMMENT '名次（系统计算，无效成绩为NULL）',
    points         INT      DEFAULT 0 COMMENT '积分（系统计算，仅前8名有值）',
    is_valid       BOOLEAN  DEFAULT TRUE COMMENT '成绩状态：TRUE-有效，FALSE-无效',
    invalid_type   VARCHAR(20) COMMENT '无效类型：OTHER_FOUL-犯规，ABSTAIN-弃权',
    invalid_reason VARCHAR(255) COMMENT '无效原因描述（内部存储，is_valid=FALSE时不为空）',
    is_locked      BOOLEAN  DEFAULT FALSE COMMENT '是否锁定：FALSE-未锁定，TRUE-已锁定',
    create_time    DATETIME DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
    update_time    DATETIME DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP COMMENT '更新时间',
    UNIQUE KEY uk_game_event_round_road (competition_id, event_id, round, road),
    INDEX idx_event_id_locked (event_id, is_locked),
    INDEX idx_team_id (team_id),
    FOREIGN KEY (competition_id) REFERENCES fun_games (competition_id),
    FOREIGN KEY (event_id) REFERENCES fun_game_events (id),
    FOREIGN KEY (team_id) REFERENCES fun_game_teams (id)
) ENGINE = InnoDB
  CHARSET = utf8mb4 COMMENT ='趣味运动会成绩表';

CREATE TABLE IF NOT EXISTS fun_game_volunteers
(
    id             BIGINT AUTO_INCREMENT PRIMARY KEY COMMENT '主键',
    competition_id CHAR(32)     NOT NULL COMMENT '所属活动',
    name           VARCHAR(100) NOT NULL COMMENT '姓名',
    student_number VARCHAR(50)  NOT NULL COMMENT '学号',
    password       VARCHAR(64)  NOT NULL COMMENT '登录密码（随机12位密码的hash值）',
    position       VARCHAR(50)  NOT NULL COMMENT '职位：EXECUTIVE_PRESIDENT-审核员，TIMER-录入员',
    create_time    DATETIME DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
    UNIQUE KEY uk_game_student (competition_id, student_number),
    FOREIGN KEY (competition_id) REFERENCES fun_games (competition_id)
) ENGINE = InnoDB
  CHARSET = utf8mb4 COMMENT ='趣味运动会志愿者关联表';
ALTER TABLE fun_game_volunteers
    ADD COLUMN road TINYINT NOT NULL DEFAULT -1 COMMENT '道次';

UPDATE competition_achievement
SET time = 'EVENING'
WHERE time = 'MORNING';
