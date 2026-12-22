USE
detail_db;


INSERT INTO news (title, content, type, publish_time)
VALUES ("NNN",
        '[
          {
            "type": "text",
            "data": "测试新闻内容"
          },
          {
            "type": "image",
            "url": "http://47.121.28.18:5173/activity/getImage?uuid=f3800f585b7a447c9f177ac736dbc0c5&type=jpg",
            "preview": "我是一张图片"
          },
          {
            "type": "video",
            "data": "http://47.121.28.18:5173/activity/getVideo?uuid=846705b63d0041b383b7491418f78481&type=mp4",
            "preview": "我是一段视频"
          },
          {
            "type": "image",
            "data": "http://47.121.28.18:5173/activity/getImage?uuid=f3800f585b7a447c9f177ac736dbc0c5&type=jpg"
          },
          {
            "type": "text",
            "data": "<a href="
            /excellentAthletes/getExcellentAthletesById
            ?
            id=3
            ">LiHUa</a> is an excellent athlete"
          }
        ]',
        "HHH",
        NOW());

INSERT INTO alumnus (NAME, AGE, GRADE, IMG_URL, INTRODUCTION, PASSWORD)
VALUES ("MURPHY955", 25, "A", "https://via.placeholder.com/150", "MURPHY955 is a good athlete", "123456");

INSERT INTO leader (name, age, img_url, introduction, position)
VALUES ("张三", 30, "https://via.placeholder.com/150", "John is a good leader", "President");
INSERT INTO leader (name, age, img_url, introduction, position)
VALUES ("李四", 31, "https://via.placeholder.com/150", "Mary is a good leader", "Vice President");

INSERT INTO manager (user_name, password)
VALUES ("admin", "a26b45b84ae59f3be8b917fbad74d7775eef3f8f68741634b571caf14307c0e7");

INSERT INTO manager (user_name, password)
VALUES ("adnmin1", "f969248d621bcded4a3582a1c3b17a71eedfefa9120c36ee3bd1957438cd55b9");

INSERT INTO manager (user_name, password)
VALUES ("user1", "a26b45b84ae59f3be8b917fbad74d7775eef3f8f68741634b571caf14307c0e7");

INSERT INTO competition_details
(competition_id, detail_id, athlete_name, athlete_id, register_event, college, athlete_group)
VALUES ("b9bad5922889491ca868ec570bed48fc", "1", "张三", "1", "MAN_FREESTYLE_50M&&MAN_FREESTYLE_100M&&", "清华大学",
        "A");