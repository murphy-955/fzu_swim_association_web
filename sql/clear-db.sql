USE detail_db;

DROP TABLE IF EXISTS news;

DROP TABLE IF EXISTS alumnus_contract;

DROP TABLE IF EXISTS alumnus;

Drop TABLE IF EXISTS alumnus_signature;

DROP TABLE IF EXISTS alumnus_discussion;

DROP TABLE IF EXISTS leader;

DROP TABLE IF EXISTS manager;

DROP TABLE IF EXISTS athlete;

DROP TABLE IF EXISTS competitions;

ALTER TABLE foul_detail
    DROP FOREIGN KEY fk_foul_achievement;
DROP TABLE IF EXISTS foul_detail;
DROP TABLE IF EXISTS competition_volunteer;

DROP TABLE IF EXISTS competition_achievement;

-- 趣味运动会（按外键依赖顺序从子到父清理）
DROP TABLE IF EXISTS fun_game_results;

DROP TABLE IF EXISTS fun_game_team_members;

DROP TABLE IF EXISTS fun_game_volunteers;

DROP TABLE IF EXISTS fun_game_teams;

DROP TABLE IF EXISTS fun_game_events;

DROP TABLE IF EXISTS fun_games;