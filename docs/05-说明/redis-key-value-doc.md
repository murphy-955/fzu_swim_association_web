# redis 键值对说明

## 1.校友

### 1.1 校友token

**键**

```
alumnus:token:{id}
```

**值**

```
{token}
```

**ttl**

24小时

## 志愿者

### 志愿者token

**键**

```
volunteer:game:{competition_idSHA1的前6位}:stuNum:{学生学号md5后的前8位}
```

**值**

```
{token}
```

**ttl**

24小时

