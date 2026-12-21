---
title: 默认模块
language_tabs:
  - shell: Shell
  - http: HTTP
  - javascript: JavaScript
  - ruby: Ruby
  - python: Python
  - php: PHP
  - java: Java
  - go: Go
toc_footers: []
includes: []
search: true
code_clipboard: true
highlight_theme: darkula
headingLevel: 2
generator: "@tarslib/widdershins v4.0.30"

---

# 默认模块

Base URLs:

# Authentication

# 显示福州大学游泳协会的主要活动信息(新闻)

## GET 获取新闻列表

GET /activity/getNewsList

获取新闻列表
获取新闻列表，支持分页

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|page|query|integer| 是 |none|
|limit|query|integer| 是 |none|

> 返回示例

> 200 Response

```json
{
  "data": null
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 获取新闻列表(管理员)

POST /activity/getNewsList

管理员获取所有新闻列表
获取新闻列表(管理员)
管理员获取新闻列表，支持查询已删除新闻

> Body 请求参数

```json
{
  "token": "string",
  "page": 0,
  "limit": 0
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[DeletedNewsListVo](#schemadeletednewslistvo)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": [
    {
      "id": "",
      "title": "",
      "content": [
        {}
      ],
      "view": "",
      "type": "",
      "deleted": "",
      "publishTime": ""
    }
  ]
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## GET 获取新闻详情

GET /activity/getNewsDetail

获取新闻详情
根据ID获取新闻详情

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|id|query|integer| 是 |none|

> 返回示例

> 200 Response

```json
{
  "data": {
    "id": "",
    "title": "",
    "content": [
      {}
    ],
    "view": "",
    "type": "",
    "deleted": "",
    "publishTime": ""
  }
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## GET 获取图片

GET /activity/getImage

获取图片
根据UUID获取图片

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|uuid|query|string| 是 |none|
|type|query|string| 是 |none|

> 返回示例

> 200 Response

```json
[
  0
]
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|Inline|

### 返回数据结构

## GET 获取视频

GET /activity/getVideo

获取视频
根据UUID获取视频

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|uuid|query|string| 是 |none|
|type|query|string| 是 |none|

> 返回示例

> 200 Response

```json
[
  0
]
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|Inline|

### 返回数据结构

# 运动员报名接口

## POST 运动员报名

POST /sport/register

运动员报名接口
运动员报名
运动员报名参加比赛

> Body 请求参数

```json
{
  "name": "string",
  "academicNumber": "string",
  "sportType": "string",
  "college": "string",
  "competitionId": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[AthleteRegisterVo](#schemaathleteregistervo)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": null
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## GET 获取比赛列表

GET /sport/getGameList

获取比赛名称和uuid接口
获取比赛列表
获取可供报名的比赛列表

> 返回示例

> 200 Response

```json
{
  "data": [
    {
      "competitionId": "",
      "competitionName": ""
    }
  ]
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 预览报名信息

POST /sport/preview

预览报名信息接口
预览报名信息
管理员预览比赛报名信息

> Body 请求参数

```json
{
  "token": "string",
  "gameId": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[PreviewRegisterInformationVo](#schemapreviewregisterinformationvo)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": {
    "competitionName": "",
    "athleteDetail": [
      {
        "athleteName": "",
        "athleteId": "",
        "college": "",
        "registerEvent": [
          ""
        ]
      }
    ],
    "endTime": "",
    "collegeActivityLimit": "",
    "athleteActivityLimit": "",
    "sameActivityMaxLimit": "",
    "leaderPhone": "",
    "allowedColleges": [
      ""
    ],
    "allowedEvents": [
      ""
    ]
  }
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 导出报名信息

POST /sport/export

导出报名信息接口为xlsx文件
导出报名信息
导出比赛报名信息为xlsx文件

> Body 请求参数

```json
{
  "token": "string",
  "gameId": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[PreviewRegisterInformationVo](#schemapreviewregisterinformationvo)| 否 |none|

> 返回示例

> 200 Response

```json
{}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|Inline|

### 返回数据结构

## GET 获取比赛信息

GET /sport/getGameInfo

获取比赛信息
根据比赛ID获取比赛详细信息

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|competitionId|query|string| 是 |none|

> 返回示例

> 200 Response

```json
{
  "data": [
    {
      "enum": "",
      "name": ""
    }
  ]
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

# 接受领导请求

## GET 获取领导列表

GET /leader/getLeaderList

获取领导列表
获取所有领导的列表信息

> 返回示例

> 200 Response

```json
{
  "data": [
    {
      "id": "",
      "name": "",
      "age": "",
      "imgUrl": "",
      "introduction": "",
      "position": ""
    }
  ]
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## GET 获取领导详情

GET /leader/getLeaderDetail

获取领导详情
根据ID获取领导的详细信息

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|id|query|integer| 是 |领导ID|

> 返回示例

> 200 Response

```json
{
  "data": {
    "id": "",
    "name": "",
    "age": "",
    "imgUrl": "",
    "introduction": "",
    "position": ""
  }
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

# 优秀运动员控制层

## GET 获取优秀运动员列表

GET /alumnus/getAlumnusList

获取优秀运动员列表
获取优秀运动员列表
获取优秀运动员列表，支持分页

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|page|query|integer| 是 |none|
|limit|query|integer| 是 |none|

> 返回示例

> 200 Response

```json
{
  "data": null
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## GET 获取优秀运动员详情

GET /alumnus/getAlumnusDetail

获取优秀运动员详情
根据ID获取优秀运动员详情

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|id|query|integer| 是 |none|

> 返回示例

> 200 Response

```json
{
  "data": {
    "id": 0,
    "name": "",
    "age": "",
    "grade": "",
    "imgUrl": "",
    "introduction": "",
    "whetherInSchool": false,
    "password": ""
  }
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 优秀运动员登录

POST /alumnus/login

优秀运动员登录
优秀运动员登录接口

> Body 请求参数

```json
{
  "username": "string",
  "password": "string",
  "token": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[AlumnusLoginVo](#schemaalumnusloginvo)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": {
    "token": ""
  }
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 更新优秀运动员信息

POST /alumnus/updateInfo

更新优秀运动员信息
更新优秀运动员个人信息

> Body 请求参数

```json
{
  "username": "string",
  "password": "string",
  "token": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[AlumnusLoginVo](#schemaalumnusloginvo)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": null
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 发表评论

POST /alumnus/discuss

发表评论
优秀运动员发表评论

> Body 请求参数

```json
{
  "token": "string",
  "content": "string",
  "discussionAlumnusId": 0
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[AlumnusDiscussionVo](#schemaalumnusdiscussionvo)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": null
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## GET 获取评论列表

GET /alumnus/getDiscussionList

获取评论列表
获取优秀运动员的评论列表，支持分页

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|page|query|integer| 是 |none|
|limit|query|integer| 是 |none|
|id|query|integer| 是 |none|

> 返回示例

> 200 Response

```json
{
  "data": null
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

# 运动员控制层

## GET 运动员登录接口

GET /athlete/login

运动员登录接口

> 返回示例

> 200 Response

```json
{}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|Inline|

### 返回数据结构

## GET 获取SessionId接口

GET /athlete/getSessionId

获取SessionId接口
根据code获取SessionId

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|code|query|string| 是 |登录凭证|
|s|query|string| 否 |额外参数|

> 返回示例

> 200 Response

```json
{
  "": {}
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

# 管理员控制层

## POST 管理员登录

POST /admin/login

管理员登录
管理员登录接口，返回登录结果和token

> Body 请求参数

```json
{
  "loginType": "string",
  "userName": "string",
  "password": "string",
  "ip": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[ManagerLoginVo](#schemamanagerloginvo)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "": {}
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 获取管理员列表

POST /admin/getAdminList

管理员湖获取其他管理员的列表
获取管理员列表
管理员获取其他管理员的列表

> Body 请求参数

```json
{
  "token": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[GetManagerListVo](#schemagetmanagerlistvo)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": [
    {
      "id": 0,
      "userName": "",
      "password": ""
    }
  ]
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 删除管理员

POST /admin/deleteAdmin

管理员删除其他管理员
删除管理员
管理员删除其他管理员

> Body 请求参数

```json
{
  "token": "string",
  "adminId": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[DeleteAdminVo](#schemadeleteadminvo)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": null
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 添加管理员

POST /admin/addAdmin

管理员添加其他管理员
添加管理员
管理员添加其他管理员

> Body 请求参数

```json
{
  "token": "string",
  "adminName": "string",
  "password": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[AddAdminVo](#schemaaddadminvo)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": null
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 更新管理员信息

POST /admin/updateAdmin

管理员更新其他管理员信息
更新管理员信息
管理员更新其他管理员信息

> Body 请求参数

```json
{
  "token": "string",
  "id": "string",
  "adminName": "string",
  "password": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[UpdateAdminVo](#schemaupdateadminvo)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": null
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 删除新闻

POST /admin/deleteNews

删除新闻<br>
注意，这里的删除只是将数据库news的deleted字段设置为false，并不会真正删除，后续恢复操作见[com.fzuswimassociation.service.ManagerService#withdrawNews(com.fzuswimassociation.pojo.vo.DeleteNewsVo)]
删除新闻
将数据库news的deleted字段设置为false，并不会真正删除

> Body 请求参数

```json
{
  "id": 0,
  "token": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[DeleteNewsVoCheckToDeleteNews](#schemadeletenewsvochecktodeletenews)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": null
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 恢复删除新闻

POST /admin/withdrawNews

恢复删除新闻<br>
将数据库的deleted字段恢复为true
恢复删除新闻
将数据库的deleted字段恢复为true

> Body 请求参数

```json
{
  "id": 0,
  "token": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[DeleteNewsVoCheckToDeleteNews](#schemadeletenewsvochecktodeletenews)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": null
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 添加领导

POST /admin/addLeader

添加领导
添加领导
添加领导信息

> Body 请求参数

```json
{
  "token": "string",
  "name": "string",
  "age": 0,
  "introduction": "string",
  "position": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[AddLeaderVoAddLeaderGroup](#schemaaddleadervoaddleadergroup)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": null
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 删除领导

POST /admin/deleteLeader

删除领导<br>
这个是真删了
删除领导
删除领导信息

> Body 请求参数

```json
{
  "id": 0,
  "token": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[DeleteNewsVoCheckToDeleteNews](#schemadeletenewsvochecktodeletenews)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": null
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 添加优秀运动员

POST /admin/addAlumnus

添加优秀运动员
添加优秀运动员
添加优秀运动员信息

> Body 请求参数

```json
{
  "token": "string",
  "name": "string",
  "age": 0,
  "grade": "string",
  "introduction": "string",
  "whetherInSchool": true,
  "password": "string",
  "imgUrl": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[AddAlumnusVoAddExcellentAthlete](#schemaaddalumnusvoaddexcellentathlete)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": null
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 删除优秀运动员

POST /admin/deleteAlumnus

删除优秀运动员
删除优秀运动员信息

> Body 请求参数

```json
{
  "id": 0,
  "token": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[DeleteNewsVoCheckToDeleteNews](#schemadeletenewsvochecktodeletenews)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": null
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 上传新闻

POST /admin/uploadNews

上传新闻
上传新闻信息

> Body 请求参数

```json
{
  "token": "string",
  "title": "string",
  "content": [
    {
      "type": "string",
      "data": "string",
      "url": "string",
      "preview": "string"
    }
  ]
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[UploadNewsVo](#schemauploadnewsvo)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": null
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 上传图片

POST /admin/uploadImage

上传图片
上传新闻图片

> Body 请求参数

```yaml
token: string
file: string

```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|object| 否 |none|
|» token|body|string| 否 |none|
|» file|body|string(binary)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": {
    "url": ""
  }
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 上传视频

POST /admin/uploadVideo

上传视频
上传新闻视频

> Body 请求参数

```yaml
token: string
file: string

```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|object| 否 |none|
|» token|body|string| 否 |none|
|» file|body|string(binary)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": {
    "videoUrl": ""
  }
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 发布报名列表

POST /admin/postSignUpList

发布报名列表
发布报名列表信息

> Body 请求参数

```json
{
  "token": "string",
  "athleteLists": [
    {
      "name": "string",
      "academicNumber": "string",
      "college": "SCHOOL_OF_ELECTRICAL_ENGINEERING_AND_AUTOMATION"
    }
  ],
  "activityTypes": [
    "MAN_FREESTYLE_50M"
  ],
  "colleges": [
    "SCHOOL_OF_ELECTRICAL_ENGINEERING_AND_AUTOMATION"
  ],
  "collegeActivityLimits": 0,
  "athleteActivityLimits": 0,
  "sameActivityMaxLimit": 0,
  "competitionName": "string",
  "leaderPhone": "string",
  "startTime": "string",
  "endTime": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[ManagerUploadRegisterVo](#schemamanageruploadregistervo)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "data": null
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

## POST 更新发布时间

POST /admin/updatePublishTime

更新发布时间
更新新闻发布时间

> Body 请求参数

```json
{
  "token": "string",
  "newsId": "string",
  "updatePublishTime": "string"
}
```

### 请求参数

|名称|位置|类型|必选|说明|
|---|---|---|---|---|
|body|body|[UpdatePublishTimeVo](#schemaupdatepublishtimevo)| 否 |none|

> 返回示例

> 200 Response

```json
{
  "statusCode": 200,
  "message": "成功"
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

# 报名控制类

## GET 获取学院详情

GET /register/getCollegeDetail

获取学院详情
获取学院详情列表

> 返回示例

> 200 Response

```json
{
  "data": {
    "": ""
  }
}
```

### 返回结果

|状态码|状态码含义|说明|数据模型|
|---|---|---|---|
|200|[OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)|none|[MapObject](#schemamapobject)|

# 数据模型

<h2 id="tocS_data">data</h2>

<a id="schemadata"></a>
<a id="schema_data"></a>
<a id="tocSdata"></a>
<a id="tocsdata"></a>

```json
{
  "key": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|key|string|false|none||none|

<h2 id="tocS_MapObject">MapObject</h2>

<a id="schemamapobject"></a>
<a id="schema_MapObject"></a>
<a id="tocSmapobject"></a>
<a id="tocsmapobject"></a>

```json
{
  "data": {
    "key": "string"
  }
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|data|[data](#schemadata)|false|none||none|

<h2 id="tocS_content">content</h2>

<a id="schemacontent"></a>
<a id="schema_content"></a>
<a id="tocScontent"></a>
<a id="tocscontent"></a>

```json
{
  "type": "string",
  "data": "string",
  "view": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|type|string|false|none||添加新闻数据|
|data|string|false|none||none|
|view|string|false|none||none|

<h2 id="tocS_DeletedNewsListVo">DeletedNewsListVo</h2>

<a id="schemadeletednewslistvo"></a>
<a id="schema_DeletedNewsListVo"></a>
<a id="tocSdeletednewslistvo"></a>
<a id="tocsdeletednewslistvo"></a>

```json
{
  "token": "string",
  "page": 0,
  "limit": 0
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|token|string|true|none||none|
|page|integer|false|none||none|
|limit|integer|false|none||none|

<h2 id="tocS_AthleteRegisterVo">AthleteRegisterVo</h2>

<a id="schemaathleteregistervo"></a>
<a id="schema_AthleteRegisterVo"></a>
<a id="tocSathleteregistervo"></a>
<a id="tocsathleteregistervo"></a>

```json
{
  "name": "string",
  "academicNumber": "string",
  "sportType": "string",
  "college": "string",
  "competitionId": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|name|string|true|none||none|
|academicNumber|string|true|none||none|
|sportType|string|true|none||none|
|college|string|true|none||none|
|competitionId|string|true|none||none|

<h2 id="tocS_AthleteDetail">AthleteDetail</h2>

<a id="schemaathletedetail"></a>
<a id="schema_AthleteDetail"></a>
<a id="tocSathletedetail"></a>
<a id="tocsathletedetail"></a>

```json
{
  "athleteName": "string",
  "athleteId": "string",
  "college": "SCHOOL_OF_ELECTRICAL_ENGINEERING_AND_AUTOMATION",
  "registerEvent": [
    "MAN_FREESTYLE_50M"
  ]
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|athleteName|string|false|none||none|
|athleteId|string|false|none||none|
|college|string|false|none||none|
|registerEvent|[string]|false|none||none|

#### 枚举值

|属性|值|
|---|---|
|college|SCHOOL_OF_ELECTRICAL_ENGINEERING_AND_AUTOMATION|
|college|SCHOOL_OF_MECHANICAL_ENGINEERING_AND_AUTOMATION|
|college|SCHOOL_OF_MATHEMATICS_AND_STATISTICS|
|college|SCHOOL_OF_CHEMICAL_ENGINEERING|
|college|SCHOOL_OF_CIVIL_ENGINEERING|
|college|SCHOOL_OF_ENVIRONMENTAL_AND_SAFETY_ENGINEERING|
|college|SCHOOL_OF_ECONOMICS_AND_MANAGEMENT|
|college|SCHOOL_OF_BIOLOGICAL_SCIENCES_AND_ENGINEERING|
|college|SCHOOL_OF_FOREIGN_CHINESE_LANGUAGES|
|college|SCHOOL_OF_COMPUTER_AND_BIG_DATA_INCLUDE_SCHOOL_OF_SOFTWARE_INCLUDE_SCHOOL_OF_ARTIFICIAL_INTELLIGENCE|
|college|SCHOOL_OF_PHYSICS_AND_INFORMATION_ENGINEERING_AND_SCHOOL_OF_MICROELECTRONICS|
|college|SCHOOL_OF_CHEMISTRY|
|college|SCHOOL_OF_ARCHITECTURE_AND_URBAN_RURAL_PLANNING|
|college|ZIJIN_ADDRESS_AND_SCHOOL_OF_MINING|
|college|XIAMEN_ACADEMY_OF_ARTS_AND_CRAFTS|
|college|SCHOOL_OF_MATERIALS_SCIENCE_AND_ENGINEERING|
|college|SCHOOL_OF_LAW|
|college|ZHICHENG_COLLEGE|
|college|SCHOOL_OF_ADVANCED_MANUFACTURING_AND_OCEAN_COLLEGE|
|college|SCHOOL_OF_CONTINUING_EDUCATION|
|college|SCHOOL_OF_MARXISM|
|college|FACULTY_OF_HUMANITIES_AND_SOCIAL_SCIENCES|
|college|MAYNOOTH_INTERNATIONAL_SCHOOL_OF_ENGINEERING|
|college|MEDICAL_COLLEGE_OF_FZU|
|college|FUTURE_MEMBRANE_TECHNOLOGY_INSTITUTE|
|college|INTERDISCIPLINARY_RESEARCH_INSTITUTE_OF_MEDICINE_AND_ENGINEERING|
|college|DEPARTMENT_OF_PHYSICAL_EDUCATION_AND_RESEARCH|

<h2 id="tocS_PreviewRegisterInformationVo">PreviewRegisterInformationVo</h2>

<a id="schemapreviewregisterinformationvo"></a>
<a id="schema_PreviewRegisterInformationVo"></a>
<a id="tocSpreviewregisterinformationvo"></a>
<a id="tocspreviewregisterinformationvo"></a>

```json
{
  "token": "string",
  "gameId": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|token|string|true|none||none|
|gameId|string|true|none||none|

<h2 id="tocS_ManagerLoginVo">ManagerLoginVo</h2>

<a id="schemamanagerloginvo"></a>
<a id="schema_ManagerLoginVo"></a>
<a id="tocSmanagerloginvo"></a>
<a id="tocsmanagerloginvo"></a>

```json
{
  "loginType": "string",
  "userName": "string",
  "password": "string",
  "ip": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|loginType|string|false|none||none|
|userName|string|false|none||none|
|password|string|false|none||none|
|ip|string|false|none||none|

<h2 id="tocS_AlumnusLoginVo">AlumnusLoginVo</h2>

<a id="schemaalumnusloginvo"></a>
<a id="schema_AlumnusLoginVo"></a>
<a id="tocSalumnusloginvo"></a>
<a id="tocsalumnusloginvo"></a>

```json
{
  "username": "string",
  "password": "string",
  "token": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|username|string|false|none||none|
|password|string|false|none||none|
|token|string|false|none||none|

<h2 id="tocS_DeleteNewsVoCheckToDeleteNews">DeleteNewsVoCheckToDeleteNews</h2>

<a id="schemadeletenewsvochecktodeletenews"></a>
<a id="schema_DeleteNewsVoCheckToDeleteNews"></a>
<a id="tocSdeletenewsvochecktodeletenews"></a>
<a id="tocsdeletenewsvochecktodeletenews"></a>

```json
{
  "id": 0,
  "token": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|id|integer|true|none||none|
|token|string|true|none||none|

<h2 id="tocS_GetManagerListVo">GetManagerListVo</h2>

<a id="schemagetmanagerlistvo"></a>
<a id="schema_GetManagerListVo"></a>
<a id="tocSgetmanagerlistvo"></a>
<a id="tocsgetmanagerlistvo"></a>

```json
{
  "token": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|token|string|true|none||none|

<h2 id="tocS_AlumnusDiscussionVo">AlumnusDiscussionVo</h2>

<a id="schemaalumnusdiscussionvo"></a>
<a id="schema_AlumnusDiscussionVo"></a>
<a id="tocSalumnusdiscussionvo"></a>
<a id="tocsalumnusdiscussionvo"></a>

```json
{
  "token": "string",
  "content": "string",
  "discussionAlumnusId": 0
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|token|string|true|none||none|
|content|string|false|none||none|
|discussionAlumnusId|integer(int64)|true|none||被讨论的校友id|

<h2 id="tocS_AddLeaderVoAddLeaderGroup">AddLeaderVoAddLeaderGroup</h2>

<a id="schemaaddleadervoaddleadergroup"></a>
<a id="schema_AddLeaderVoAddLeaderGroup"></a>
<a id="tocSaddleadervoaddleadergroup"></a>
<a id="tocsaddleadervoaddleadergroup"></a>

```json
{
  "token": "string",
  "name": "string",
  "age": 0,
  "introduction": "string",
  "position": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|token|string|true|none||none|
|name|string|false|none||none|
|age|integer|false|none||none|
|introduction|string|false|none||none|
|position|string|false|none||none|

<h2 id="tocS_DeleteAdminVo">DeleteAdminVo</h2>

<a id="schemadeleteadminvo"></a>
<a id="schema_DeleteAdminVo"></a>
<a id="tocSdeleteadminvo"></a>
<a id="tocsdeleteadminvo"></a>

```json
{
  "token": "string",
  "adminId": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|token|string|true|none||none|
|adminId|string|true|none||none|

<h2 id="tocS_AddExcellentAthleteVoAddExcellentAthlete">AddExcellentAthleteVoAddExcellentAthlete</h2>

<a id="schemaaddexcellentathletevoaddexcellentathlete"></a>
<a id="schema_AddExcellentAthleteVoAddExcellentAthlete"></a>
<a id="tocSaddexcellentathletevoaddexcellentathlete"></a>
<a id="tocsaddexcellentathletevoaddexcellentathlete"></a>

```json
{
  "token": "string",
  "name": "string",
  "age": "string",
  "grade": "string",
  "introduction": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|token|string|true|none||none|
|name|string|false|none||none|
|age|string|false|none||none|
|grade|string|false|none||none|
|introduction|string|false|none||none|

<h2 id="tocS_AddAdminVo">AddAdminVo</h2>

<a id="schemaaddadminvo"></a>
<a id="schema_AddAdminVo"></a>
<a id="tocSaddadminvo"></a>
<a id="tocsaddadminvo"></a>

```json
{
  "token": "string",
  "adminName": "string",
  "password": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|token|string|true|none||none|
|adminName|string|true|none||none|
|password|string|true|none||none|

<h2 id="tocS_ContentCheckUploadNews">ContentCheckUploadNews</h2>

<a id="schemacontentcheckuploadnews"></a>
<a id="schema_ContentCheckUploadNews"></a>
<a id="tocScontentcheckuploadnews"></a>
<a id="tocscontentcheckuploadnews"></a>

```json
{
  "type": "string",
  "data": {}
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|type|string|false|none||none|
|data|object|false|none||none|

<h2 id="tocS_UpdateAdminVo">UpdateAdminVo</h2>

<a id="schemaupdateadminvo"></a>
<a id="schema_UpdateAdminVo"></a>
<a id="tocSupdateadminvo"></a>
<a id="tocsupdateadminvo"></a>

```json
{
  "token": "string",
  "id": "string",
  "adminName": "string",
  "password": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|token|string|true|none||none|
|id|string|true|none||none|
|adminName|string|true|none||none|
|password|string|true|none||none|

<h2 id="tocS_Content">Content</h2>

<a id="schemacontent"></a>
<a id="schema_Content"></a>
<a id="tocScontent"></a>
<a id="tocscontent"></a>

```json
{
  "type": "string",
  "data": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|type|string|false|none||none|
|data|string|false|none||none|

<h2 id="tocS_UploadNewsVoCheckUploadNews">UploadNewsVoCheckUploadNews</h2>

<a id="schemauploadnewsvocheckuploadnews"></a>
<a id="schema_UploadNewsVoCheckUploadNews"></a>
<a id="tocSuploadnewsvocheckuploadnews"></a>
<a id="tocsuploadnewsvocheckuploadnews"></a>

```json
{
  "token": "string",
  "title": "string",
  "content": [
    {
      "type": "string",
      "data": {}
    }
  ]
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|token|string|true|none||none|
|title|string|true|none||none|
|content|[[ContentCheckUploadNews](#schemacontentcheckuploadnews)]|true|none||none|

<h2 id="tocS_UploadNewsVo">UploadNewsVo</h2>

<a id="schemauploadnewsvo"></a>
<a id="schema_UploadNewsVo"></a>
<a id="tocSuploadnewsvo"></a>
<a id="tocsuploadnewsvo"></a>

```json
{
  "token": "string",
  "title": "string",
  "content": [
    {
      "type": "string",
      "data": "string",
      "url": "string",
      "preview": "string"
    }
  ]
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|token|string|false|none||none|
|title|string|false|none||none|
|content|[[NewsDetail](#schemanewsdetail)]|false|none||none|

<h2 id="tocS_UploadVideoVoCheckUploadNews">UploadVideoVoCheckUploadNews</h2>

<a id="schemauploadvideovocheckuploadnews"></a>
<a id="schema_UploadVideoVoCheckUploadNews"></a>
<a id="tocSuploadvideovocheckuploadnews"></a>
<a id="tocsuploadvideovocheckuploadnews"></a>

```json
{
  "token": "string",
  "video": [
    0
  ],
  "title": "string",
  "videoPreviewImg": [
    0
  ],
  "content": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|token|string|false|none||none|
|video|[integer]|false|none||none|
|title|string|false|none||none|
|videoPreviewImg|[integer]|false|none||none|
|content|string|false|none||none|

<h2 id="tocS_AthleteList">AthleteList</h2>

<a id="schemaathletelist"></a>
<a id="schema_AthleteList"></a>
<a id="tocSathletelist"></a>
<a id="tocsathletelist"></a>

```json
{
  "name": "string",
  "academicNumber": "string",
  "college": "SCHOOL_OF_ELECTRICAL_ENGINEERING_AND_AUTOMATION"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|name|string|false|none||none|
|academicNumber|string|false|none||none|
|college|string|false|none||none|

#### 枚举值

|属性|值|
|---|---|
|college|SCHOOL_OF_ELECTRICAL_ENGINEERING_AND_AUTOMATION|
|college|SCHOOL_OF_MECHANICAL_ENGINEERING_AND_AUTOMATION|
|college|SCHOOL_OF_MATHEMATICS_AND_STATISTICS|
|college|SCHOOL_OF_CHEMICAL_ENGINEERING|
|college|SCHOOL_OF_CIVIL_ENGINEERING|
|college|SCHOOL_OF_ENVIRONMENTAL_AND_SAFETY_ENGINEERING|
|college|SCHOOL_OF_ECONOMICS_AND_MANAGEMENT|
|college|SCHOOL_OF_BIOLOGICAL_SCIENCES_AND_ENGINEERING|
|college|SCHOOL_OF_FOREIGN_CHINESE_LANGUAGES|
|college|SCHOOL_OF_COMPUTER_AND_BIG_DATA_INCLUDE_SCHOOL_OF_SOFTWARE_INCLUDE_SCHOOL_OF_ARTIFICIAL_INTELLIGENCE|
|college|SCHOOL_OF_PHYSICS_AND_INFORMATION_ENGINEERING_AND_SCHOOL_OF_MICROELECTRONICS|
|college|SCHOOL_OF_CHEMISTRY|
|college|SCHOOL_OF_ARCHITECTURE_AND_URBAN_RURAL_PLANNING|
|college|ZIJIN_ADDRESS_AND_SCHOOL_OF_MINING|
|college|XIAMEN_ACADEMY_OF_ARTS_AND_CRAFTS|
|college|SCHOOL_OF_MATERIALS_SCIENCE_AND_ENGINEERING|
|college|SCHOOL_OF_LAW|
|college|ZHICHENG_COLLEGE|
|college|SCHOOL_OF_ADVANCED_MANUFACTURING_AND_OCEAN_COLLEGE|
|college|SCHOOL_OF_CONTINUING_EDUCATION|
|college|SCHOOL_OF_MARXISM|
|college|FACULTY_OF_HUMANITIES_AND_SOCIAL_SCIENCES|
|college|MAYNOOTH_INTERNATIONAL_SCHOOL_OF_ENGINEERING|
|college|MEDICAL_COLLEGE_OF_FZU|
|college|FUTURE_MEMBRANE_TECHNOLOGY_INSTITUTE|
|college|INTERDISCIPLINARY_RESEARCH_INSTITUTE_OF_MEDICINE_AND_ENGINEERING|
|college|DEPARTMENT_OF_PHYSICAL_EDUCATION_AND_RESEARCH|

<h2 id="tocS_ManagerUploadRegisterVo">ManagerUploadRegisterVo</h2>

<a id="schemamanageruploadregistervo"></a>
<a id="schema_ManagerUploadRegisterVo"></a>
<a id="tocSmanageruploadregistervo"></a>
<a id="tocsmanageruploadregistervo"></a>

```json
{
  "token": "string",
  "athleteLists": [
    {
      "name": "string",
      "academicNumber": "string",
      "college": "SCHOOL_OF_ELECTRICAL_ENGINEERING_AND_AUTOMATION"
    }
  ],
  "activityTypes": [
    "MAN_FREESTYLE_50M"
  ],
  "colleges": [
    "SCHOOL_OF_ELECTRICAL_ENGINEERING_AND_AUTOMATION"
  ],
  "collegeActivityLimits": 0,
  "athleteActivityLimits": 0,
  "sameActivityMaxLimit": 0,
  "competitionName": "string",
  "leaderPhone": "string",
  "startTime": "string",
  "endTime": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|token|string|true|none||none|
|athleteLists|[[AthleteList](#schemaathletelist)]|true|none||none|
|activityTypes|[string]|true|none||none|
|colleges|[string]|false|none||none|
|collegeActivityLimits|integer|false|none||none|
|athleteActivityLimits|integer|true|none||none|
|sameActivityMaxLimit|integer|false|none||none|
|competitionName|string|true|none||none|
|leaderPhone|string|false|none||none|
|startTime|string|false|none||none|
|endTime|string|true|none||none|

<h2 id="tocS_InsertNewsVo">InsertNewsVo</h2>

<a id="schemainsertnewsvo"></a>
<a id="schema_InsertNewsVo"></a>
<a id="tocSinsertnewsvo"></a>
<a id="tocsinsertnewsvo"></a>

```json
{
  "token": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|token|string|false|none||none|

<h2 id="tocS_AddAlumnusVoAddExcellentAthlete">AddAlumnusVoAddExcellentAthlete</h2>

<a id="schemaaddalumnusvoaddexcellentathlete"></a>
<a id="schema_AddAlumnusVoAddExcellentAthlete"></a>
<a id="tocSaddalumnusvoaddexcellentathlete"></a>
<a id="tocsaddalumnusvoaddexcellentathlete"></a>

```json
{
  "token": "string",
  "name": "string",
  "age": 0,
  "grade": "string",
  "introduction": "string",
  "whetherInSchool": true,
  "password": "string",
  "imgUrl": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|token|string|true|none||none|
|name|string|false|none||none|
|age|integer|false|none||none|
|grade|string|false|none||none|
|introduction|string|false|none||none|
|whetherInSchool|boolean|false|none||none|
|password|string|false|none||none|
|imgUrl|string|false|none||none|

<h2 id="tocS_UpdateNewsVoCheckUploadNews">UpdateNewsVoCheckUploadNews</h2>

<a id="schemaupdatenewsvocheckuploadnews"></a>
<a id="schema_UpdateNewsVoCheckUploadNews"></a>
<a id="tocSupdatenewsvocheckuploadnews"></a>
<a id="tocsupdatenewsvocheckuploadnews"></a>

```json
{
  "token": "string",
  "title": "string",
  "content": [
    {
      "type": "string",
      "data": {}
    }
  ]
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|token|string|true|none||none|
|title|string|true|none||none|
|content|[[ContentCheckUploadNews](#schemacontentcheckuploadnews)]|true|none||none|

<h2 id="tocS_NewsDetail">NewsDetail</h2>

<a id="schemanewsdetail"></a>
<a id="schema_NewsDetail"></a>
<a id="tocSnewsdetail"></a>
<a id="tocsnewsdetail"></a>

```json
{
  "type": "string",
  "data": "string",
  "url": "string",
  "preview": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|type|string|false|none||none|
|data|string|false|none||none|
|url|string|false|none||none|
|preview|string|false|none||none|

<h2 id="tocS_UpdatePublishTimeVo">UpdatePublishTimeVo</h2>

<a id="schemaupdatepublishtimevo"></a>
<a id="schema_UpdatePublishTimeVo"></a>
<a id="tocSupdatepublishtimevo"></a>
<a id="tocsupdatepublishtimevo"></a>

```json
{
  "token": "string",
  "newsId": "string",
  "updatePublishTime": "string"
}

```

### 属性

|名称|类型|必选|约束|中文名|说明|
|---|---|---|---|---|---|
|token|string|true|none||none|
|newsId|string|true|none||none|
|updatePublishTime|string|false|none||none|

