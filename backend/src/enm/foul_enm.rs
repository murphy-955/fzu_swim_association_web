// Copyright (c) 2026 murphy-955
// Licensed under the MIT License

use serde::{Deserialize, Serialize};

use super::volunteer_authority_enm::VolunteerAuthorityEnm;
use super::volunteer_position_enm::VolunteerPositionEnm;

/// 犯规类型枚举
///
/// 基于 World Aquatics Competition Regulations (2026-02-18) 和
/// Swimming Rule Quick Reference Infraction Sheet (2026-03-13) 制定。
/// `permissions` 表示允许记录该类犯规的权限位掩码，与职位权限按位与结果非零即可提交。
///
/// 作者：李泽聿，**邓景仁（上海体育大学）**
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR")]
pub enum FoulEnm {
    /// 出发抢跳：在出发信号发出前离开出发台或水中出发位置
    #[serde(rename = "FALSE_START")]
    #[sqlx(rename = "FALSE_START")]
    FalseStart,
    /// 出发姿势违规：未按规则要求采取正确的出发姿势（如仰泳未抓住握手器等）
    /// 仰泳出发：至少有一个脚趾在出发板上
    /// 双脚脚趾不能超过水面
    /// 至少有一只脚位于出发台前缘
    #[serde(rename = "ILLEGAL_START_POSITION")]
    #[sqlx(rename = "ILLEGAL_START_POSITION")]
    IllegalStartPosition,
    /// 在出发信号发出前启动
    /// 2026规则 Article 4.4: 如信号已发出则比赛继续，完成后取消资格；
    /// 如信号未发出则召回重新出发
    #[serde(rename = "START_BEFORE_SIGNAL")]
    #[sqlx(rename = "START_BEFORE_SIGNAL")]
    StartBeforeSignal,
    /// 入水超过15米
    /// 注: 蛙泳不适用
    /// 2026规则 Article 5.3, 6.3, 8.6: 15米线前头必须露出水面
    #[serde(rename = "MORE_THAN_15_METERS_INTO_THE_WATER")]
    #[sqlx(rename = "MORE_THAN_15_METERS_INTO_THE_WATER")]
    MoreThan15MetersIntoTheWater,
    /// 自由泳游尽违规在, 身体完全潜入水中
    /// 2026规则 Article 5.4: 游进过程中完全潜入水中（到达终点前5米除外）
    #[serde(rename = "FREESTYLE_SWIM_IN_VIOLATION_BODY_TOTALLY_SUBMERGED")]
    #[sqlx(rename = "FREESTYLE_SWIM_IN_VIOLATION_BODY_TOTALLY_SUBMERGED")]
    FreestyleSwimInViolationBodyTotallySubmerged,
    /// 自由泳转身或到达终点时未触壁
    /// 2026规则 Article 5.2
    #[serde(rename = "FREESTYLE_DID_NOT_TOUCH_WALL")]
    #[sqlx(rename = "FREESTYLE_DID_NOT_TOUCH_WALL")]
    FreestyleDidNotTouchWall,
    /// 仰泳游尽过程中，违反身体俯卧原则
    /// 注: 对以下情况不适用
    /// 转身过程中，可以转过垂直面至俯卧姿势
    /// 2026规则 Article 6.2: 除转身外必须保持仰卧姿势
    #[serde(rename = "BACKSTROKE_SWIM_IN_VIOLATION_SUPINE_POSITION")]
    #[sqlx(rename = "BACKSTROKE_SWIM_IN_VIOLATION_SUPINE_POSITION")]
    BackstrokeSwimInViolationSupinePosition,
    /// 仰泳游尽过程中，身体完全没入水中
    /// 注: 对以下情况不适用
    /// 除了到边的前5米
    /// 2026规则 Article 6.5
    #[serde(rename = "BACKSTROKE_SWIM_IN_VIOLATION_BODY_TOTALLY_UNDER_WATER")]
    #[sqlx(rename = "BACKSTROKE_SWIM_IN_VIOLATION_BODY_TOTALLY_UNDER_WATER")]
    BackstrokeSwimInViolationBodyTotallyUnderWater,
    /// 仰泳转身蹬离池壁后未保持仰卧姿势
    /// 2026规则 Article 6.4
    #[serde(rename = "BACKSTROKE_TURN_NOT_ON_BACK_AFTER_LEAVE_WALL")]
    #[sqlx(rename = "BACKSTROKE_TURN_NOT_ON_BACK_AFTER_LEAVE_WALL")]
    BackstrokeTurnNotOnBackAfterLeaveWall,
    /// 仰泳转身时没有立即开始转身动作
    /// 2026规则 Article 6.4
    #[serde(rename = "BACKSTROKE_TURN_NOT_INITIATED_IMMEDIATELY")]
    #[sqlx(rename = "BACKSTROKE_TURN_NOT_INITIATED_IMMEDIATELY")]
    BackstrokeTurnNotInitiatedImmediately,
    /// 仰泳到达终点时未保持仰卧姿势
    /// 2026规则 Article 6.5
    #[serde(rename = "BACKSTROKE_FINISH_NOT_ON_BACK")]
    #[sqlx(rename = "BACKSTROKE_FINISH_NOT_ON_BACK")]
    BackstrokeFinishNotOnBack,
    /// 蛙泳长划手中向后划水超过臀线
    /// 2026规则 Article 7.4: 除出发和转身后第一次划水外，手不得划回超过髋线
    #[serde(rename = "BREASTSTROKE_LONG_SWIM_BACK_TO_SHOULDER")]
    #[sqlx(rename = "BREASTSTROKE_LONG_SWIM_BACK_TO_SHOULDER")]
    BreaststrokeLongSwimBackToShoulder,
    /// 蛙泳出发或转身后第一次蹬腿前做超过一次的蝶泳腿
    /// 2026规则 Article 7.1: 只允许一次蝶泳腿
    #[serde(rename = "BREASTSTROKE_LONG_SWIM_BITE_LEGS_OVER_1_TIME")]
    #[sqlx(rename = "BREASTSTROKE_LONG_SWIM_BITE_LEGS_OVER_1_TIME")]
    BreaststrokeLongSwimBiteLegsOver1Time,
    /// 蛙泳出发或转身后，在第二次划臂两手划至最宽点开始向内划水前，头未露出水面
    /// 2026规则 Article 7.1
    #[serde(rename = "BREASTSTROKE_LONG_SWIM_HEAD_EXPOSED")]
    #[sqlx(rename = "BREASTSTROKE_LONG_SWIM_HEAD_EXPOSED")]
    BreaststrokeLongSwimHeadExposed,
    /// 蛙泳游进时手未从胸前向前推出
    /// 2026规则 Article 7.4: 双手必须从胸前一起向前推出
    #[serde(rename = "BREASTSTROKE_HANDS_NOT_PUSHED_FROM_BREAST")]
    #[sqlx(rename = "BREASTSTROKE_HANDS_NOT_PUSHED_FROM_BREAST")]
    BreaststrokeHandsNotPushedFromBreast,
    /// 蛙泳游进时肘部未保持在水下
    /// 2026规则 Article 7.4: 除转身前最后一次划水、转身中、到达终点前最后一次划水外，
    /// 肘部必须在水下
    #[serde(rename = "BREASTSTROKE_ELBOWS_NOT_UNDER_WATER")]
    #[sqlx(rename = "BREASTSTROKE_ELBOWS_NOT_UNDER_WATER")]
    BreaststrokeElbowsNotUnderWater,
    /// 蛙泳游进时手划回超过髋线
    /// 2026规则 Article 7.4: 除出发和转身后第一次划水外
    #[serde(rename = "BREASTSTROKE_HANDS_BEYOND_HIP_LINE")]
    #[sqlx(rename = "BREASTSTROKE_HANDS_BEYOND_HIP_LINE")]
    BreaststrokeHandsBeyondHipLine,
    /// 蛙泳游进时头未在每个动作周期中露出水面
    /// 2026规则 Article 7.5
    #[serde(rename = "BREASTSTROKE_HEAD_NOT_EXPOSED_EACH_CYCLE")]
    #[sqlx(rename = "BREASTSTROKE_HEAD_NOT_EXPOSED_EACH_CYCLE")]
    BreaststrokeHeadNotExposedEachCycle,
    /// 蛙泳蹬腿时脚未向外翻转
    /// 2026规则 Article 7.6: 脚的蹬水部分必须向外
    #[serde(rename = "BREASTSTROKE_FEET_NOT_TURNED_OUT")]
    #[sqlx(rename = "BREASTSTROKE_FEET_NOT_TURNED_OUT")]
    BreaststrokeFeetNotTurnedOut,
    /// 蛙泳游进中做向下海豚式打腿
    /// 2026规则 Article 7.6: 除7.1允许的一次外，不得做向下海豚式打腿
    #[serde(rename = "BREASTSTROKE_DOWNWARD_BUTTERFLY_KICK")]
    #[sqlx(rename = "BREASTSTROKE_DOWNWARD_BUTTERFLY_KICK")]
    BreaststrokeDownwardButterflyKick,
    /// 蛙泳身体必须俯卧
    /// 2026规则 Article 7.2: 除转身触壁后外，身体必须保持俯卧
    #[serde(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_BODY_MUST_SUPINE")]
    #[sqlx(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_BODY_MUST_SUPINE")]
    BreaststrokeSwimInViolationBodyMustSupine,
    /// 蛙泳动作周期没有按一次手一次腿的顺序进行
    /// 2026规则 Article 7.3: 动作周期必须是一次划臂和一次蹬腿的顺序
    #[serde(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_ACTION_CYCLE_NOT_ONE_HAND_ONE_LEG")]
    #[sqlx(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_ACTION_CYCLE_NOT_ONE_HAND_ONE_LEG")]
    BreaststrokeSwimInViolationActionCycleNotOneHandOneLeg,
    /// 蛙泳两臂动作不同时
    /// 2026规则 Article 7.3: 两臂动作必须同时，不得交替
    #[serde(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_BOTH_ARMS_SHOULDER_ACTION_DIFFERENT")]
    #[sqlx(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_BOTH_ARMS_SHOULDER_ACTION_DIFFERENT")]
    BreaststrokeSwimInViolationBothArmsShoulderActionDifferent,
    /// 蛙泳腿部动作不是同时进行的
    /// 2026规则 Article 7.5: 两腿动作必须同时，不得交替
    #[serde(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_LEGS_NOT_SAME_LEVEL")]
    #[sqlx(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_LEGS_NOT_SAME_LEVEL")]
    BreaststrokeSwimInViolationLegsNotSameLevel,
    /// 蛙泳腿两腿交替打水
    /// 2026规则 Article 7.5
    #[serde(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_LEGS_SWITCH_POSITION")]
    #[sqlx(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_LEGS_SWITCH_POSITION")]
    BreaststrokeSwimInViolationLegsSwitchPosition,
    /// 蛙泳肘部超出水面
    /// 注：转身前最后一次划水、转身中、终点前最后一次划水除外
    #[serde(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_ELBOW_OUT_OF_WATER")]
    #[sqlx(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_ELBOW_OUT_OF_WATER")]
    BreaststrokeSwimInViolationElbowOutOfWater,
    /// 蛙泳两臂动作不在同一水平面
    /// 2026规则: 两手必须同时从胸前向前推出
    #[serde(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_BOTH_ARMS_SHOULDER_ACTION_NOT_SAME_LEVEL")]
    #[sqlx(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_BOTH_ARMS_SHOULDER_ACTION_NOT_SAME_LEVEL")]
    BreaststrokeSwimInViolationBothArmsShoulderActionNotSameLevel,
    /// 蛙泳手两手没有从胸前伸出
    #[serde(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_HANDS_NOT_EXTENDED_FROM_CHEST")]
    #[sqlx(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_HANDS_NOT_EXTENDED_FROM_CHEST")]
    BreaststrokeSwimInViolationHandsNotExtendedFromChest,
    /// 蛙泳一次腿部动作完成后，腿部出现上扬或下压现象
    #[serde(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_RISE_OR_DEPRESSION_AFTER_ONE_LEG")]
    #[sqlx(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_RISE_OR_DEPRESSION_AFTER_ONE_LEG")]
    BreaststrokeSwimInViolationRiseOrDepressionAfterOneLeg,
    /// 在蛙泳蹬腿过程中，两脚必须做外翻动作
    #[serde(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_LEGS_NOT_EXTENDED_FROM_WATER")]
    #[sqlx(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_LEGS_NOT_EXTENDED_FROM_WATER")]
    BreaststrokeSwimInViolationLegsNotExtendedFromWater,
    /// 蝶泳两手臂未同时前摆，或手臂未同时向后划水
    /// 2026规则 Article 8.3
    #[serde(rename = "BUTTERFLY_SWIM_IN_VIOLATION_BOTH_ARMS_SHOULDER_NOT_BOTH_SHOULDER_ACTION")]
    #[sqlx(rename = "BUTTERFLY_SWIM_IN_VIOLATION_BOTH_ARMS_SHOULDER_NOT_BOTH_SHOULDER_ACTION")]
    ButterflySwimInViolationBothArmsShoulderNotBothShoulderAction,
    /// 蝶泳双臂未经空中前摆
    /// 2026规则 Article 8.3: 两臂必须同时在水面上向前摆动
    #[serde(rename = "BUTTERFLY_SWIM_IN_VIOLATION_BOTH_ARMS_SHOULDER_NOT_SHOULDER_ACTION")]
    #[sqlx(rename = "BUTTERFLY_SWIM_IN_VIOLATION_BOTH_ARMS_SHOULDER_NOT_SHOULDER_ACTION")]
    ButterflySwimInViolationBothArmsShoulderNotShoulderAction,
    /// 蝶泳游进过程中出现仰卧姿势
    /// 2026规则 Article 8.2: 除转身触壁后外，不得转成仰卧
    #[serde(rename = "BUTTERFLY_SWIM_IN_VIOLATION_SUPINE_POSITION")]
    #[sqlx(rename = "BUTTERFLY_SWIM_IN_VIOLATION_SUPINE_POSITION")]
    ButterflySwimInViolationSupinePosition,
    /// 蝶泳腿两腿动作不同时
    /// 2026规则 Article 8.4
    #[serde(rename = "BUTTERFLY_SWIM_IN_VIOLATION_LEGS_ACTION_DIFFERENT")]
    #[sqlx(rename = "BUTTERFLY_SWIM_IN_VIOLATION_LEGS_ACTION_DIFFERENT")]
    ButterflySwimInViolationLegsActionDifferent,
    /// 蝶泳腿两腿交替打水
    /// 2026规则 Article 8.4: 两腿上下动作必须同时，不得交替
    #[serde(rename = "BUTTERFLY_SWIM_IN_VIOLATION_LEGS_SWITCH_SWIM")]
    #[sqlx(rename = "BUTTERFLY_SWIM_IN_VIOLATION_LEGS_SWITCH_SWIM")]
    ButterflySwimInViolationLegsSwitchSwim,
    /// 蝶泳腿动作中出现蛙泳腿动作
    /// 2026规则 Article 8.4: 不允许蛙泳蹬腿动作
    #[serde(rename = "BUTTERFLY_SWIM_IN_VIOLATION_LEGS_BUTTERFLY_ACTION")]
    #[sqlx(rename = "BUTTERFLY_SWIM_IN_VIOLATION_LEGS_BUTTERFLY_ACTION")]
    ButterflySwimInViolationLegsButterflyAction,
    /// 蝶泳游进过程中，身体完全没入水中
    /// 2026规则 Article 8.6: 除转身和到达终点前5米外，身体必须露出水面
    #[serde(rename = "BUTTERFLY_SWIM_IN_VIOLATION_BODY_TOTALLY_UNDER_WATER")]
    #[sqlx(rename = "BUTTERFLY_SWIM_IN_VIOLATION_BODY_TOTALLY_UNDER_WATER")]
    ButterflySwimInViolationBodyTotallyUnderWater,
    /// 蝶泳出发或转身后在水下做超过一次划臂
    /// 2026规则 Article 8.6: 只允许一次划臂在水下
    #[serde(rename = "BUTTERFLY_MORE_THAN_ONE_ARM_PULL_UNDERWATER")]
    #[sqlx(rename = "BUTTERFLY_MORE_THAN_ONE_ARM_PULL_UNDERWATER")]
    ButterflyMoreThanOneArmPullUnderwater,
    /// 未按蝶泳，仰泳，蛙泳，自由泳顺序游尽
    /// 2026规则 Article 9.1: 个人混合泳顺序
    #[serde(rename = "INDIVIDUAL_MEDLEY_SWIM_IN_VIOLATION_NOT_FOLLOW_ORDER")]
    #[sqlx(rename = "INDIVIDUAL_MEDLEY_SWIM_IN_VIOLATION_NOT_FOLLOW_ORDER")]
    IndividualMedleySwimInViolationNotFollowOrder,
    /// 混合泳的自由泳，采用蝶泳或仰泳或蛙泳的技术
    /// 2026规则 Article 5.1, 9.3: 自由泳段不得采用其他三种泳姿
    #[serde(rename = "INDIVIDUAL_MEDLEY_SWIM_IN_VIOLATION_MIXED_TECHNIQUE")]
    #[sqlx(rename = "INDIVIDUAL_MEDLEY_SWIM_IN_VIOLATION_MIXED_TECHNIQUE")]
    IndividualMedleySwimInViolationMixedTechnique,
    /// 混合泳接力没有按照仰，蛙，蝶，自的顺序游尽
    /// 2026规则 Article 9.2
    #[serde(rename = "MEDLEY_RELAY_SWIM_IN_VIOLATION_NOT_FOLLOW_ORDER")]
    #[sqlx(rename = "MEDLEY_RELAY_SWIM_IN_VIOLATION_NOT_FOLLOW_ORDER")]
    MedleyRelaySwimInViolationNotFollowOrder,
    /// 混合泳蛙泳转自由泳段转身前未恢复俯卧姿势就做打腿或划水动作
    /// 2026规则 Article 9.3: 必须在任何踢腿或划水前恢复俯卧姿势
    #[serde(rename = "MEDLEY_FREESTYLE_KICK_BEFORE_RETURN_PRONE")]
    #[sqlx(rename = "MEDLEY_FREESTYLE_KICK_BEFORE_RETURN_PRONE")]
    MedleyFreestyleKickBeforeReturnProne,
    /// 自由泳转身时，身体任何部分未接触池壁
    /// 2026规则 Article 10.2.3
    #[serde(rename = "FREESTYLE_TURNING_VIOLATION_BODY_NOT_TOUCH_POOL")]
    #[sqlx(rename = "FREESTYLE_TURNING_VIOLATION_BODY_NOT_TOUCH_POOL")]
    FreestyleTurningViolationBodyNotTouchPool,
    /// 自由泳转身后，头没有在15米内离开水面
    /// 2026规则 Article 5.3
    #[serde(rename = "FREESTYLE_TURNING_VIOLATION_HEAD_NOT_LEAVE_WATER")]
    #[sqlx(rename = "FREESTYLE_TURNING_VIOLATION_HEAD_NOT_LEAVE_WATER")]
    FreestyleTurningViolationHeadNotLeaveWater,
    /// 仰泳转身时，身体转为俯卧后做多次连续的单臂划水或双臂同时划水动作
    /// 2026规则 Article 6.4: 只允许立即连续的单臂划水或双臂同时划水
    #[serde(rename = "BACKSTROKE_TURNING_VIOLATION_DOUBLE_ARM_SWIM")]
    #[sqlx(rename = "BACKSTROKE_TURNING_VIOLATION_DOUBLE_ARM_SWIM")]
    BackstrokeTurningViolationDoubleArmSwim,
    /// 仰泳蹬离池壁后，呈俯卧姿势
    /// 2026规则 Article 6.4
    #[serde(rename = "BACKSTROKE_TURNING_VIOLATION_SUPINE_POSITION")]
    #[sqlx(rename = "BACKSTROKE_TURNING_VIOLATION_SUPINE_POSITION")]
    BackstrokeTurningViolationSupinePosition,
    /// 仰泳转身时，身体任意部位未接触池壁
    /// 2026规则 Article 6.4
    #[serde(rename = "BACKSTROKE_TURNING_VIOLATION_BODY_NOT_TOUCH_POOL")]
    #[sqlx(rename = "BACKSTROKE_TURNING_VIOLATION_BODY_NOT_TOUCH_POOL")]
    BackstrokeTurningViolationBodyNotTouchPool,
    /// 蛙泳转身时，两手未同时触壁
    /// 2026规则 Article 7.7: 必须双手分开同时触壁
    #[serde(rename = "BREASTSTROKE_TURNING_VIOLATION_BOTH_HANDS_NOT_TOUCH_POOL")]
    #[sqlx(rename = "BREASTSTROKE_TURNING_VIOLATION_BOTH_HANDS_NOT_TOUCH_POOL")]
    BreaststrokeTurningViolationBothHandsNotTouchPool,
    /// 蛙泳转身时，身体任意部分未接触池壁
    /// 2026规则 Article 7.7
    #[serde(rename = "BREASTSTROKE_TURNING_VIOLATION_BODY_NOT_TOUCH_POOL")]
    #[sqlx(rename = "BREASTSTROKE_TURNING_VIOLATION_BODY_NOT_TOUCH_POOL")]
    BreaststrokeTurningViolationBodyNotTouchPool,
    /// 蛙泳转身时，身体出现仰卧姿势
    /// 2026规则 Article 7.2: 除转身触壁后外，身体必须俯卧
    #[serde(rename = "BREASTSTROKE_TURNING_VIOLATION_SUPINE_POSITION")]
    #[sqlx(rename = "BREASTSTROKE_TURNING_VIOLATION_SUPINE_POSITION")]
    BreaststrokeTurningViolationSupinePosition,
    /// 蛙泳转身后，第一次蛙泳蹬腿前，做超过一次的蝶泳腿
    /// 2026规则 Article 7.1
    #[serde(rename = "BREASTSTROKE_TURNING_VIOLATION_DOUBLE_LEG_SWIM")]
    #[sqlx(rename = "BREASTSTROKE_TURNING_VIOLATION_DOUBLE_LEG_SWIM")]
    BreaststrokeTurningViolationDoubleLegSwim,
    /// 蛙泳转身后，在第2次划臂两手划至最宽点开始向内划水前，头没有露出水面
    /// 2026规则 Article 7.1
    #[serde(rename = "BREASTSTROKE_TURNING_VIOLATION_HEAD_NOT_EXPOSED_WATER")]
    #[sqlx(rename = "BREASTSTROKE_TURNING_VIOLATION_HEAD_NOT_EXPOSED_WATER")]
    BreaststrokeTurningViolationHeadNotExposedWater,
    /// 蝶泳转身时，单手转身
    /// 2026规则 Article 8.5: 必须双手同时触壁
    #[serde(rename = "BUTTERFLY_TURNING_VIOLATION_SINGLE_ARM_SWIM")]
    #[sqlx(rename = "BUTTERFLY_TURNING_VIOLATION_SINGLE_ARM_SWIM")]
    ButterflyTurningViolationSingleArmSwim,
    /// 蝶泳转身时，仰卧姿势
    /// 2026规则 Article 8.2
    #[serde(rename = "BUTTERFLY_TURNING_VIOLATION_SUPINE_POSITION")]
    #[sqlx(rename = "BUTTERFLY_TURNING_VIOLATION_SUPINE_POSITION")]
    ButterflyTurningViolationSupinePosition,
    /// 蝶泳转身后，头没有在15米标志线之前露出水面
    /// 2026规则 Article 8.6
    #[serde(rename = "BUTTERFLY_TURNING_VIOLATION_HEAD_NOT_EXPOSED_WATER")]
    #[sqlx(rename = "BUTTERFLY_TURNING_VIOLATION_HEAD_NOT_EXPOSED_WATER")]
    ButterflyTurningViolationHeadNotExposedWater,
    /// 蝶泳转身后，在水下划手超过一次
    /// 2026规则 Article 8.6: 只允许一次划臂
    #[serde(rename = "BUTTERFLY_TURNING_VIOLATION_SWIM_HAND_UNDER_WATER")]
    #[sqlx(rename = "BUTTERFLY_TURNING_VIOLATION_SWIM_HAND_UNDER_WATER")]
    ButterflyTurningViolationSwimHandUnderWater,
    /// 蝶泳转身时，身体任意部分未触壁
    /// 2026规则 Article 8.5
    #[serde(rename = "BUTTERFLY_TURNING_VIOLATION_BODY_NOT_TOUCH_POOL")]
    #[sqlx(rename = "BUTTERFLY_TURNING_VIOLATION_BODY_NOT_TOUCH_POOL")]
    ButterflyTurningViolationBodyNotTouchPool,
    /// 混合泳转身时，身体任意部分未触壁
    /// 2026规则 Article 10.2.3
    #[serde(rename = "MEDLEY_TURNING_VIOLATION_BODY_NOT_TOUCH_POOL")]
    #[sqlx(rename = "MEDLEY_TURNING_VIOLATION_BODY_NOT_TOUCH_POOL")]
    MedleyTurningViolationBodyNotTouchPool,
    /// 混合泳转身时，头没有在15米标志线之前露出水面(除了蛙泳)
    /// 2026规则 Article 5.3, 6.3, 8.6
    #[serde(rename = "MEDLEY_TURNING_VIOLATION_HEAD_NOT_EXPOSED_WATER")]
    #[sqlx(rename = "MEDLEY_TURNING_VIOLATION_HEAD_NOT_EXPOSED_WATER")]
    MedleyTurningViolationHeadNotExposedWater,
    /// 混合泳在仰泳转蛙泳时，触壁前采用了俯卧姿势
    /// 2026规则 Article 6.2: 除转身外必须保持仰卧
    #[serde(rename = "MEDLEY_TURNING_VIOLATION_SUPINE_POSITION")]
    #[sqlx(rename = "MEDLEY_TURNING_VIOLATION_SUPINE_POSITION")]
    MedleyTurningViolationSupinePosition,
    /// 蝶泳转仰泳和蛙泳转自由泳时，单手接触池壁
    /// 2026规则 Article 8.5, 7.7: 必须双手同时触壁
    #[serde(rename = "MEDLEY_TURNING_VIOLATION_SINGLE_ARM_SWIM")]
    #[sqlx(rename = "MEDLEY_TURNING_VIOLATION_SINGLE_ARM_SWIM")]
    MedleyTurningViolationSingleArmSwim,
    /// 蝶泳转仰泳和蛙泳转自由泳时,采用了自由泳滚翻
    /// 2026规则: 蝶泳和蛙泳必须使用双手触壁转身
    #[serde(rename = "MEDLEY_TURNING_VIOLATION_FREESTYLE_ROLL_FLIP")]
    #[sqlx(rename = "MEDLEY_TURNING_VIOLATION_FREESTYLE_ROLL_FLIP")]
    MedleyTurningViolationFreestyleRollFlip,
    /// 未完成全程：未按规定距离完成比赛
    /// 2026规则 Article 10.2.1
    #[serde(rename = "INCOMPLETE_DISTANCE")]
    #[sqlx(rename = "INCOMPLETE_DISTANCE")]
    IncompleteDistance,
    /// 游出泳道：在比赛过程中游入其他泳道
    /// 2026规则 Article 10.2.2
    #[serde(rename = "LANE_DEVIATION")]
    #[sqlx(rename = "LANE_DEVIATION")]
    LaneDeviation,
    /// 干扰其他运动员：阻碍、干扰其他运动员正常比赛
    /// 2026规则 Article 10.2.6
    #[serde(rename = "INTERFERENCE")]
    #[sqlx(rename = "INTERFERENCE")]
    Interference,
    /// 拉拽分道线：比赛中拉拽分道线
    /// 2026规则 Article 10.2.5
    #[serde(rename = "LANE_ROPE_PULLING")]
    #[sqlx(rename = "LANE_ROPE_PULLING")]
    LaneRopePulling,
    /// 池底行走：在自由泳或混合泳自由泳段比赛中行走（站立允许）
    /// 2026规则 Article 10.2.4: 除自由泳外，站立或行走于池底均属违规
    #[serde(rename = "WALKING_ON_BOTTOM")]
    #[sqlx(rename = "WALKING_ON_BOTTOM")]
    WalkingOnBottom,
    /// 在非自由泳比赛（或混合泳非自由泳段）站立于池底
    /// 2026规则 Article 10.2.4
    #[serde(rename = "STANDING_ON_BOTTOM")]
    #[sqlx(rename = "STANDING_ON_BOTTOM")]
    StandingOnBottom,
    /// 到达终点未触壁：到达终点时未用身体任何部分触及池壁
    /// 2026规则 Article 10.2.3
    #[serde(rename = "FINISH_NO_TOUCH")]
    #[sqlx(rename = "FINISH_NO_TOUCH")]
    FinishNoTouch,
    /// 蝶泳，蛙泳以单手到边
    /// 2026规则 Article 7.7, 8.5: 必须双手同时触壁
    #[serde(rename = "FINISH_SINGLE_ARM_SWIM")]
    #[sqlx(rename = "FINISH_SINGLE_ARM_SWIM")]
    FinishSingleArmSwim,
    /// 仰泳到达终点线前，改变仰卧姿势
    /// 2026规则 Article 6.5: 到达终点时必须保持仰卧
    #[serde(rename = "FINISH_SUPINE_POSITION")]
    #[sqlx(rename = "FINISH_SUPINE_POSITION")]
    FinishSupinePosition,
    /// 接力交接违规：前一名运动员尚未触壁后一名运动员即离开出发台
    /// 2026规则 Article 10.4.5
    #[serde(rename = "RELAY_EARLY_TAKEOFF")]
    #[sqlx(rename = "RELAY_EARLY_TAKEOFF")]
    RelayEarlyTakeoff,
    /// 接力队员违规入水：非该棒运动员在比赛未结束时进入水中
    /// 2026规则 Article 10.4.6
    #[serde(rename = "RELAY_ILLEGAL_ENTRY")]
    #[sqlx(rename = "RELAY_ILLEGAL_ENTRY")]
    RelayIllegalEntry,
    /// 接力顺序错误：未按报名顺序游接力棒次
    /// 2026规则 Article 10.4.2
    #[serde(rename = "RELAY_ORDER_VIOLATION")]
    #[sqlx(rename = "RELAY_ORDER_VIOLATION")]
    RelayOrderViolation,
    /// 接力队未按报名名单顺序游进
    /// 2026规则 Article 10.4.2
    #[serde(rename = "RELAY_NOT_IN_ORDER_LISTED")]
    #[sqlx(rename = "RELAY_NOT_IN_ORDER_LISTED")]
    RelayNotInOrderListed,
    /// 接力交接未从出发台开始
    /// 2026规则 Article 10.4.4
    #[serde(rename = "RELAY_EXCHANGE_NOT_FROM_PLATFORM")]
    #[sqlx(rename = "RELAY_EXCHANGE_NOT_FROM_PLATFORM")]
    RelayExchangeNotFromPlatform,
    /// 接力队员在完成比赛前重新入水
    /// 2026规则 Article 10.4.6
    #[serde(rename = "RELAY_REENTERED_WATER_BEFORE_FINISH")]
    #[sqlx(rename = "RELAY_REENTERED_WATER_BEFORE_FINISH")]
    RelayReenteredWaterBeforeFinish,
    /// 完成比赛后未尽快离开泳池
    /// 2026规则 Article 10.2.8
    #[serde(rename = "FAILED_LEAVE_POOL_SOON_AFTER_FINISH")]
    #[sqlx(rename = "FAILED_LEAVE_POOL_SOON_AFTER_FINISH")]
    FailedLeavePoolSoonAfterFinish,
    /// 使用配速设备或配速计划
    /// 2026规则 Article 10.2.9
    #[serde(rename = "PACE_MAKING_DEVICE_OR_PLAN")]
    #[sqlx(rename = "PACE_MAKING_DEVICE_OR_PLAN")]
    PaceMakingDeviceOrPlan,
    /// 未报名运动员进入水中
    /// 2026规则 Article 10.2.7
    #[serde(rename = "UNAUTHORIZED_ENTRY_DURING_RACE")]
    #[sqlx(rename = "UNAUTHORIZED_ENTRY_DURING_RACE")]
    UnauthorizedEntryDuringRace,
    /// 泳装违规：泳装不符合规定（如材质、覆盖范围等）
    /// 2026规则 Article 14 (原SW6)
    #[serde(rename = "ILLEGAL_SWIMMEAR")]
    #[sqlx(rename = "ILLEGAL_SWIMMEAR")]
    IllegalSwimmear,
    /// 佩戴违规设备：使用禁止的穿戴设备（如脚蹼、手蹼等）
    /// 2026规则 Article 14 (原SW10.7)
    #[serde(rename = "ILLEGAL_EQUIPMENT")]
    #[sqlx(rename = "ILLEGAL_EQUIPMENT")]
    IllegalEquipment,
    /// 广告违规：泳装或身体上的广告不符合规定
    #[serde(rename = "ADVERTISING_VIOLATION")]
    #[sqlx(rename = "ADVERTISING_VIOLATION")]
    AdvertisingViolation,
    /// 延误比赛：故意延误出发或比赛进程
    /// 2026规则 Article 4.4.2, 10.2.9
    #[serde(rename = "DELAY_OF_GAME")]
    #[sqlx(rename = "DELAY_OF_GAME")]
    DelayOfGame,
    /// 不服从裁判指令：故意不服从裁判员的合法指令
    /// 2026规则 Article 4.4
    #[serde(rename = "DISOBEDIENCE")]
    #[sqlx(rename = "DISOBEDIENCE")]
    Disobedience,
    /// 不当行为：比赛中的其他不当行为或违反体育道德行为
    #[serde(rename = "MISCONDUCT")]
    #[sqlx(rename = "MISCONDUCT")]
    Misconduct,
    /// 检录未到：检录时未按时到达
    #[serde(rename = "CALL_ROOM_ABSENCE")]
    #[sqlx(rename = "CALL_ROOM_ABSENCE")]
    CallRoomAbsence,
    /// 未经许可下水：非比赛运动员在比赛进行中进入泳池
    #[deprecated(note = "使用 UNAUTHORIZED_ENTRY_DURING_RACE 替代")]
    #[serde(rename = "UNAUTHORIZED_ENTRY")]
    #[sqlx(rename = "UNAUTHORIZED_ENTRY")]
    UnauthorizedEntry,
    /// 身体任意部位触池底
    #[deprecated(note = "使用 STANDING_ON_BOTTOM 或 WALKING_ON_BOTTOM 替代")]
    #[serde(rename = "ANY_BODY_TOUCH_BOTTOM")]
    #[sqlx(rename = "ANY_BODY_TOUCH_BOTTOM")]
    AnyBodyTouchBottom,
    /// 最大转动幅度不得达到与水平面成 90° 的角度
    /// 注: 头部对此条款不适用
    #[deprecated(note = "2026规则已删除此规定")]
    #[serde(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_MAX_TURN_ANGLE_NOT_REACH_90_DEGREES")]
    #[sqlx(rename = "BREASTSTROKE_SWIM_IN_VIOLATION_MAX_TURN_ANGLE_NOT_REACH_90_DEGREES")]
    BreaststrokeSwimInViolationMaxTurnAngleNotReach90Degrees,
    /// 自由泳游尽过程中出现仰卧姿势
    #[deprecated(note = "2026规则 Article 5.1: 自由泳可采用任何姿势，仰卧不违规")]
    #[serde(rename = "FREESTYLE_SWIM_IN_NOT_PRONE")]
    #[sqlx(rename = "FREESTYLE_SWIM_IN_NOT_PRONE")]
    FreestyleSwimInNotProne,
    /// 无犯规 如果提交的信息犯规原因为为空，默认使用无犯规
    #[serde(rename = "NO_FOUL")]
    #[sqlx(rename = "NO_FOUL")]
    NoFoul,
    /// 弃权
    #[serde(rename = "ABSTAIN")]
    #[sqlx(rename = "ABSTAIN")]
    Abstain,
    /// 其他犯规
    #[serde(rename = "OTHER_FOUL")]
    #[sqlx(rename = "OTHER_FOUL")]
    OtherFoul,
}

#[allow(deprecated)]
impl FoulEnm {
    /// 全部犯规类型枚举值（按展示顺序排列：常用 5 项在前，随后依次为蝶、仰、蛙、自、接力、其他，包含已废弃项）
    pub const ALL: &'static [Self] = &[
        Self::StartBeforeSignal,
        Self::FreestyleSwimInViolationBodyTotallySubmerged,
        Self::FreestyleDidNotTouchWall,
        Self::FinishNoTouch,
        Self::Abstain,
        Self::ButterflySwimInViolationBothArmsShoulderNotBothShoulderAction,
        Self::ButterflySwimInViolationBothArmsShoulderNotShoulderAction,
        Self::ButterflySwimInViolationSupinePosition,
        Self::ButterflySwimInViolationLegsActionDifferent,
        Self::ButterflySwimInViolationLegsSwitchSwim,
        Self::ButterflySwimInViolationLegsButterflyAction,
        Self::ButterflySwimInViolationBodyTotallyUnderWater,
        Self::ButterflyMoreThanOneArmPullUnderwater,
        Self::ButterflyTurningViolationSingleArmSwim,
        Self::ButterflyTurningViolationSupinePosition,
        Self::ButterflyTurningViolationHeadNotExposedWater,
        Self::ButterflyTurningViolationSwimHandUnderWater,
        Self::ButterflyTurningViolationBodyNotTouchPool,
        Self::BackstrokeSwimInViolationSupinePosition,
        Self::BackstrokeSwimInViolationBodyTotallyUnderWater,
        Self::BackstrokeTurnNotOnBackAfterLeaveWall,
        Self::BackstrokeTurnNotInitiatedImmediately,
        Self::BackstrokeFinishNotOnBack,
        Self::BackstrokeTurningViolationDoubleArmSwim,
        Self::BackstrokeTurningViolationSupinePosition,
        Self::BackstrokeTurningViolationBodyNotTouchPool,
        Self::BreaststrokeLongSwimBackToShoulder,
        Self::BreaststrokeLongSwimBiteLegsOver1Time,
        Self::BreaststrokeLongSwimHeadExposed,
        Self::BreaststrokeHandsNotPushedFromBreast,
        Self::BreaststrokeElbowsNotUnderWater,
        Self::BreaststrokeHandsBeyondHipLine,
        Self::BreaststrokeHeadNotExposedEachCycle,
        Self::BreaststrokeFeetNotTurnedOut,
        Self::BreaststrokeDownwardButterflyKick,
        Self::BreaststrokeSwimInViolationBodyMustSupine,
        Self::BreaststrokeSwimInViolationActionCycleNotOneHandOneLeg,
        Self::BreaststrokeSwimInViolationBothArmsShoulderActionDifferent,
        Self::BreaststrokeSwimInViolationLegsNotSameLevel,
        Self::BreaststrokeSwimInViolationLegsSwitchPosition,
        Self::BreaststrokeSwimInViolationElbowOutOfWater,
        Self::BreaststrokeSwimInViolationBothArmsShoulderActionNotSameLevel,
        Self::BreaststrokeSwimInViolationHandsNotExtendedFromChest,
        Self::BreaststrokeSwimInViolationRiseOrDepressionAfterOneLeg,
        Self::BreaststrokeSwimInViolationLegsNotExtendedFromWater,
        Self::BreaststrokeTurningViolationBothHandsNotTouchPool,
        Self::BreaststrokeTurningViolationBodyNotTouchPool,
        Self::BreaststrokeTurningViolationSupinePosition,
        Self::BreaststrokeTurningViolationDoubleLegSwim,
        Self::BreaststrokeTurningViolationHeadNotExposedWater,
        Self::BreaststrokeSwimInViolationMaxTurnAngleNotReach90Degrees,
        Self::FreestyleTurningViolationBodyNotTouchPool,
        Self::FreestyleTurningViolationHeadNotLeaveWater,
        Self::FreestyleSwimInNotProne,
        Self::RelayEarlyTakeoff,
        Self::RelayIllegalEntry,
        Self::RelayOrderViolation,
        Self::RelayNotInOrderListed,
        Self::RelayExchangeNotFromPlatform,
        Self::RelayReenteredWaterBeforeFinish,
        Self::FalseStart,
        Self::IllegalStartPosition,
        Self::MoreThan15MetersIntoTheWater,
        Self::IndividualMedleySwimInViolationNotFollowOrder,
        Self::IndividualMedleySwimInViolationMixedTechnique,
        Self::MedleyRelaySwimInViolationNotFollowOrder,
        Self::MedleyFreestyleKickBeforeReturnProne,
        Self::MedleyTurningViolationBodyNotTouchPool,
        Self::MedleyTurningViolationHeadNotExposedWater,
        Self::MedleyTurningViolationSupinePosition,
        Self::MedleyTurningViolationSingleArmSwim,
        Self::MedleyTurningViolationFreestyleRollFlip,
        Self::IncompleteDistance,
        Self::LaneDeviation,
        Self::Interference,
        Self::LaneRopePulling,
        Self::WalkingOnBottom,
        Self::StandingOnBottom,
        Self::FinishSingleArmSwim,
        Self::FinishSupinePosition,
        Self::FailedLeavePoolSoonAfterFinish,
        Self::PaceMakingDeviceOrPlan,
        Self::UnauthorizedEntryDuringRace,
        Self::IllegalSwimmear,
        Self::IllegalEquipment,
        Self::AdvertisingViolation,
        Self::DelayOfGame,
        Self::Disobedience,
        Self::Misconduct,
        Self::CallRoomAbsence,
        Self::UnauthorizedEntry,
        Self::AnyBodyTouchBottom,
        Self::NoFoul,
        Self::OtherFoul,
    ];


    /// 返回犯规的中文描述
    pub const fn description(self) -> &'static str {
        match self {
            Self::FalseStart => "出发抢跳",
            Self::IllegalStartPosition => "出发姿势违规",
            Self::StartBeforeSignal => "在出发信号发出前启动",
            Self::MoreThan15MetersIntoTheWater => "出发或转身后15米线前头未露出水面",
            Self::FreestyleSwimInViolationBodyTotallySubmerged => "自由泳游进过程中完全潜入水中",
            Self::FreestyleDidNotTouchWall => "自由泳转身或到达终点时未触壁",
            Self::BackstrokeSwimInViolationSupinePosition => "仰泳游进过程中离开仰卧姿势",
            Self::BackstrokeSwimInViolationBodyTotallyUnderWater => "仰泳游进过程中完全潜入水中",
            Self::BackstrokeTurnNotOnBackAfterLeaveWall => "仰泳转身蹬离池壁后未保持仰卧姿势",
            Self::BackstrokeTurnNotInitiatedImmediately => "仰泳转身时没有立即开始转身动作",
            Self::BackstrokeFinishNotOnBack => "仰泳到达终点时未保持仰卧姿势",
            Self::BreaststrokeLongSwimBackToShoulder => "蛙泳长划手中向后划水超过髋线",
            Self::BreaststrokeLongSwimBiteLegsOver1Time => {
                "蛙泳出发或转身后第一次蹬腿前做超过一次的蝶泳腿"
            }
            Self::BreaststrokeLongSwimHeadExposed => "蛙泳出发或转身后，第二次划臂前头未露出水面",
            Self::BreaststrokeHandsNotPushedFromBreast => "蛙泳游进时手未从胸前向前推出",
            Self::BreaststrokeElbowsNotUnderWater => "蛙泳游进时肘部未保持在水下",
            Self::BreaststrokeHandsBeyondHipLine => "蛙泳游进时手划回超过髋线",
            Self::BreaststrokeHeadNotExposedEachCycle => "蛙泳游进时头未在每个动作周期中露出水面",
            Self::BreaststrokeFeetNotTurnedOut => "蛙泳蹬腿时脚未向外翻转",
            Self::BreaststrokeDownwardButterflyKick => "蛙泳游进中做向下海豚式打腿",
            Self::BreaststrokeSwimInViolationBodyMustSupine => "蛙泳身体未保持俯卧",
            Self::BreaststrokeSwimInViolationActionCycleNotOneHandOneLeg => {
                "蛙泳动作周期没有按一次手一次腿的顺序进行"
            }
            Self::BreaststrokeSwimInViolationBothArmsShoulderActionDifferent => {
                "蛙泳两臂动作不同时"
            }
            Self::BreaststrokeSwimInViolationLegsNotSameLevel => "蛙泳腿部动作不是同时进行的",
            Self::BreaststrokeSwimInViolationLegsSwitchPosition => "蛙泳腿两腿交替打水",
            Self::BreaststrokeSwimInViolationElbowOutOfWater => "蛙泳肘部超出水面",
            Self::BreaststrokeSwimInViolationBothArmsShoulderActionNotSameLevel => {
                "蛙泳两臂动作不在同一水平面"
            }
            Self::BreaststrokeSwimInViolationHandsNotExtendedFromChest => {
                "蛙泳手两手没有从胸前伸出"
            }
            Self::BreaststrokeSwimInViolationRiseOrDepressionAfterOneLeg => {
                "蛙泳一次腿部动作完成后，腿部出现上扬或下压现象"
            }
            Self::BreaststrokeSwimInViolationLegsNotExtendedFromWater => {
                "在蛙泳蹬腿过程中，两脚必须做外翻动作"
            }
            Self::ButterflySwimInViolationBothArmsShoulderNotBothShoulderAction => {
                "蝶泳两手臂未同时前摆，或手臂未同时向后划水"
            }
            Self::ButterflySwimInViolationBothArmsShoulderNotShoulderAction => {
                "蝶泳双臂未经空中前摆"
            }
            Self::ButterflySwimInViolationSupinePosition => "蝶泳游进过程中出现仰卧姿势",
            Self::ButterflySwimInViolationLegsActionDifferent => "蝶泳腿两腿动作不同时",
            Self::ButterflySwimInViolationLegsSwitchSwim => "蝶泳腿两腿交替打水",
            Self::ButterflySwimInViolationLegsButterflyAction => "蝶泳腿动作中出现蛙泳腿动作",
            Self::ButterflySwimInViolationBodyTotallyUnderWater => "蝶泳游进过程中完全潜入水中",
            Self::ButterflyMoreThanOneArmPullUnderwater => "蝶泳出发或转身后在水下做超过一次划臂",
            Self::IndividualMedleySwimInViolationNotFollowOrder => {
                "未按蝶泳，仰泳，蛙泳，自由泳顺序游进"
            }
            Self::IndividualMedleySwimInViolationMixedTechnique => {
                "混合泳自由泳段采用蝶泳、仰泳或蛙泳技术"
            }
            Self::MedleyRelaySwimInViolationNotFollowOrder => {
                "混合泳接力没有按照仰，蛙，蝶，自的顺序游进"
            }
            Self::MedleyFreestyleKickBeforeReturnProne => {
                "混合泳自由泳段转身前未恢复俯卧姿势就做打腿或划水动作"
            }
            Self::FreestyleTurningViolationBodyNotTouchPool => {
                "自由泳转身时，身体任何部分未接触池壁"
            }
            Self::FreestyleTurningViolationHeadNotLeaveWater => {
                "自由泳转身后，头没有在15米内露出水面"
            }
            Self::BackstrokeTurningViolationDoubleArmSwim => {
                "仰泳转身时，身体转为俯卧后做多次连续的单臂划水或双臂同时划水动作"
            }
            Self::BackstrokeTurningViolationSupinePosition => "仰泳蹬离池壁后，呈俯卧姿势",
            Self::BackstrokeTurningViolationBodyNotTouchPool => {
                "仰泳转身时，身体任意部位未接触池壁"
            }
            Self::BreaststrokeTurningViolationBothHandsNotTouchPool => "蛙泳转身时，两手未同时触壁",
            Self::BreaststrokeTurningViolationBodyNotTouchPool => {
                "蛙泳转身时，身体任意部分未接触池壁"
            }
            Self::BreaststrokeTurningViolationSupinePosition => "蛙泳转身时，身体出现仰卧姿势",
            Self::BreaststrokeTurningViolationDoubleLegSwim => {
                "蛙泳转身后，第一次蛙泳蹬腿前，做超过一次的蝶泳腿"
            }
            Self::BreaststrokeTurningViolationHeadNotExposedWater => {
                "蛙泳转身后，在第2次划臂两手划至最宽点开始向内划水前，头没有露出水面"
            }
            Self::ButterflyTurningViolationSingleArmSwim => "蝶泳转身时，单手转身",
            Self::ButterflyTurningViolationSupinePosition => "蝶泳转身时，仰卧姿势",
            Self::ButterflyTurningViolationHeadNotExposedWater => {
                "蝶泳转身后，头没有在15米标志线之前露出水面"
            }
            Self::ButterflyTurningViolationSwimHandUnderWater => "蝶泳转身后，在水下划手超过一次",
            Self::ButterflyTurningViolationBodyNotTouchPool => "蝶泳转身时，身体任意部分未触壁",
            Self::MedleyTurningViolationBodyNotTouchPool => "混合泳转身时，身体任意部分未触壁",
            Self::MedleyTurningViolationHeadNotExposedWater => {
                "混合泳转身时，头没有在15米标志线之前露出水面(除了蛙泳)"
            }
            Self::MedleyTurningViolationSupinePosition => {
                "混合泳在仰泳转蛙泳时，触壁前采用了俯卧姿势"
            }
            Self::MedleyTurningViolationSingleArmSwim => "蝶泳转仰泳和蛙泳转自由泳时，单手接触池壁",
            Self::MedleyTurningViolationFreestyleRollFlip => {
                "蝶泳转仰泳和蛙泳转自由泳时,采用了自由泳滚翻"
            }
            Self::IncompleteDistance => "未完成全程",
            Self::LaneDeviation => "游出泳道",
            Self::Interference => "干扰其他运动员",
            Self::LaneRopePulling => "拉拽分道线",
            Self::WalkingOnBottom => "池底行走",
            Self::StandingOnBottom => "在非自由泳比赛中站立于池底",
            Self::FinishNoTouch => "到达终点未触壁",
            Self::FinishSingleArmSwim => "蝶泳，蛙泳以单手到边",
            Self::FinishSupinePosition => "仰泳到达终点线前，改变仰卧姿势",
            Self::RelayEarlyTakeoff => "接力交接违规",
            Self::RelayIllegalEntry => "接力队员违规入水",
            Self::RelayOrderViolation => "接力顺序错误",
            Self::RelayNotInOrderListed => "接力队未按报名名单顺序游进",
            Self::RelayExchangeNotFromPlatform => "接力交接未从出发台开始",
            Self::RelayReenteredWaterBeforeFinish => "接力队员在完成比赛前重新入水",
            Self::FailedLeavePoolSoonAfterFinish => "完成比赛后未尽快离开泳池",
            Self::PaceMakingDeviceOrPlan => "使用配速设备或配速计划",
            Self::UnauthorizedEntryDuringRace => "未报名运动员在比赛进行中进入水中",
            Self::IllegalSwimmear => "泳装违规",
            Self::IllegalEquipment => "佩戴违规设备",
            Self::AdvertisingViolation => "广告违规",
            Self::DelayOfGame => "延误比赛",
            Self::Disobedience => "不服从裁判指令",
            Self::Misconduct => "不当行为",
            Self::CallRoomAbsence => "检录未到",
            Self::UnauthorizedEntry => "未经许可下水",
            Self::AnyBodyTouchBottom => "身体任意部位触池底",
            Self::BreaststrokeSwimInViolationMaxTurnAngleNotReach90Degrees => {
                "最大转动幅度不得达到与水平面成 90° 的角度"
            }
            Self::FreestyleSwimInNotProne => "自由泳游尽过程中出现仰卧姿势",
            Self::NoFoul => "无犯规",
            Self::Abstain => "弃权",
            Self::OtherFoul => "其他犯规",
        }
    }

    /// 返回允许提交该犯规的权限位掩码
    pub const fn permissions(self) -> u32 {
        match self {
            Self::FalseStart => {
                VolunteerPositionEnm::Timer.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::IllegalStartPosition => {
                VolunteerPositionEnm::Timer.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::StartBeforeSignal => {
                VolunteerPositionEnm::Timer.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::MoreThan15MetersIntoTheWater => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::FreestyleSwimInViolationBodyTotallySubmerged => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::FreestyleDidNotTouchWall => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BackstrokeSwimInViolationSupinePosition => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BackstrokeSwimInViolationBodyTotallyUnderWater => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BackstrokeTurnNotOnBackAfterLeaveWall => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BackstrokeTurnNotInitiatedImmediately => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BackstrokeFinishNotOnBack => {
                VolunteerPositionEnm::ExecutivePresident.permissions()
                    | VolunteerPositionEnm::Timer.permissions()
            }
            Self::BreaststrokeLongSwimBackToShoulder => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeLongSwimBiteLegsOver1Time => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeLongSwimHeadExposed => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeHandsNotPushedFromBreast => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeElbowsNotUnderWater => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeHandsBeyondHipLine => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeHeadNotExposedEachCycle => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeFeetNotTurnedOut => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeDownwardButterflyKick => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeSwimInViolationBodyMustSupine => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeSwimInViolationActionCycleNotOneHandOneLeg => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeSwimInViolationBothArmsShoulderActionDifferent => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeSwimInViolationLegsNotSameLevel => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeSwimInViolationLegsSwitchPosition => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeSwimInViolationElbowOutOfWater => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeSwimInViolationBothArmsShoulderActionNotSameLevel => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeSwimInViolationHandsNotExtendedFromChest => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeSwimInViolationRiseOrDepressionAfterOneLeg => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeSwimInViolationLegsNotExtendedFromWater => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::ButterflySwimInViolationBothArmsShoulderNotBothShoulderAction => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::ButterflySwimInViolationBothArmsShoulderNotShoulderAction => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::ButterflySwimInViolationSupinePosition => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::ButterflySwimInViolationLegsActionDifferent => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::ButterflySwimInViolationLegsSwitchSwim => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::ButterflySwimInViolationLegsButterflyAction => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::ButterflySwimInViolationBodyTotallyUnderWater => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::ButterflyMoreThanOneArmPullUnderwater => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::IndividualMedleySwimInViolationNotFollowOrder => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::IndividualMedleySwimInViolationMixedTechnique => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::MedleyRelaySwimInViolationNotFollowOrder => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::MedleyFreestyleKickBeforeReturnProne => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::FreestyleTurningViolationBodyNotTouchPool => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::FreestyleTurningViolationHeadNotLeaveWater => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BackstrokeTurningViolationDoubleArmSwim => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BackstrokeTurningViolationSupinePosition => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BackstrokeTurningViolationBodyNotTouchPool => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeTurningViolationBothHandsNotTouchPool => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeTurningViolationBodyNotTouchPool => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeTurningViolationSupinePosition => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::BreaststrokeTurningViolationDoubleLegSwim => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
                    | VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
            }
            Self::BreaststrokeTurningViolationHeadNotExposedWater => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
                    | VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
            }
            Self::ButterflyTurningViolationSingleArmSwim => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::ButterflyTurningViolationSupinePosition => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::ButterflyTurningViolationHeadNotExposedWater => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
                    | VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
            }
            Self::ButterflyTurningViolationSwimHandUnderWater => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
                    | VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
            }
            Self::ButterflyTurningViolationBodyNotTouchPool => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::MedleyTurningViolationBodyNotTouchPool => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::MedleyTurningViolationHeadNotExposedWater => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
                    | VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
            }
            Self::MedleyTurningViolationSupinePosition => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::MedleyTurningViolationSingleArmSwim => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::MedleyTurningViolationFreestyleRollFlip => {
                VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::IncompleteDistance => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::LaneDeviation => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::Interference => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::LaneRopePulling => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::WalkingOnBottom => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::StandingOnBottom => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::FinishNoTouch => {
                VolunteerAuthorityEnm::InsertArrivalFoulOnly1Road.permissions()
                    | VolunteerAuthorityEnm::UpdateAllArrivalFoul.permissions()
            }
            Self::FinishSingleArmSwim => {
                VolunteerAuthorityEnm::InsertArrivalFoulOnly1Road.permissions()
                    | VolunteerAuthorityEnm::UpdateAllArrivalFoul.permissions()
            }
            Self::FinishSupinePosition => {
                VolunteerAuthorityEnm::InsertArrivalFoulOnly1Road.permissions()
                    | VolunteerAuthorityEnm::UpdateAllArrivalFoul.permissions()
            }
            Self::RelayEarlyTakeoff => {
                VolunteerAuthorityEnm::InsertAchievementsOnly1Road.permissions()
                    | VolunteerAuthorityEnm::InsertDepartureFoulOnly1Road.permissions()
                    | VolunteerAuthorityEnm::InsertArrivalFoulOnly1Road.permissions()
                    | VolunteerAuthorityEnm::UpdateAllDepartureFoul.permissions()
            }
            Self::RelayIllegalEntry => {
                VolunteerAuthorityEnm::InsertAchievementsOnly1Road.permissions()
                    | VolunteerAuthorityEnm::InsertDepartureFoulOnly1Road.permissions()
                    | VolunteerAuthorityEnm::InsertArrivalFoulOnly1Road.permissions()
                    | VolunteerAuthorityEnm::UpdateAllDepartureFoul.permissions()
            }
            Self::RelayOrderViolation => {
                VolunteerAuthorityEnm::InsertAchievementsOnly1Road.permissions()
                    | VolunteerAuthorityEnm::InsertDepartureFoulOnly1Road.permissions()
                    | VolunteerAuthorityEnm::InsertArrivalFoulOnly1Road.permissions()
                    | VolunteerAuthorityEnm::UpdateAllDepartureFoul.permissions()
            }
            Self::RelayNotInOrderListed => VolunteerPositionEnm::ExecutivePresident.permissions(),
            Self::RelayExchangeNotFromPlatform => {
                VolunteerPositionEnm::Starter.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
                    | VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
            }
            Self::RelayReenteredWaterBeforeFinish => {
                VolunteerPositionEnm::Starter.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
                    | VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
            }
            Self::FailedLeavePoolSoonAfterFinish => {
                VolunteerPositionEnm::Starter.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
                    | VolunteerPositionEnm::ReintakeInspection.permissions()
                    | VolunteerPositionEnm::RebornInspector.permissions()
            }
            Self::PaceMakingDeviceOrPlan => VolunteerPositionEnm::ExecutivePresident.permissions(),
            Self::UnauthorizedEntryDuringRace => {
                VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::IllegalSwimmear => VolunteerAuthorityEnm::UpdateAllRoadAchievements.permissions(),
            Self::IllegalEquipment => {
                VolunteerAuthorityEnm::UpdateAllRoadAchievements.permissions()
            }
            Self::AdvertisingViolation => {
                VolunteerAuthorityEnm::UpdateAllRoadAchievements.permissions()
            }
            Self::DelayOfGame => VolunteerAuthorityEnm::UpdateAllRoadAchievements.permissions(),
            Self::Disobedience => 0,
            Self::Misconduct => 0,
            Self::CallRoomAbsence => 0,
            Self::UnauthorizedEntry => 0,
            Self::AnyBodyTouchBottom => 0,
            Self::BreaststrokeSwimInViolationMaxTurnAngleNotReach90Degrees => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::FreestyleSwimInNotProne => {
                VolunteerPositionEnm::TechnicalInspectionOfSwimmingIn.permissions()
                    | VolunteerPositionEnm::ExecutivePresident.permissions()
            }
            Self::NoFoul => 0b11111111111,
            Self::Abstain => {
                VolunteerPositionEnm::ExecutivePresident.permissions()
                    | VolunteerPositionEnm::Timer.permissions()
            }
            Self::OtherFoul => 0,
        }
    }

    /// 返回对应的 前端名字符串
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FalseStart => "FALSE_START",
            Self::IllegalStartPosition => "ILLEGAL_START_POSITION",
            Self::StartBeforeSignal => "START_BEFORE_SIGNAL",
            Self::MoreThan15MetersIntoTheWater => "MORE_THAN_15_METERS_INTO_THE_WATER",
            Self::FreestyleSwimInViolationBodyTotallySubmerged => {
                "FREESTYLE_SWIM_IN_VIOLATION_BODY_TOTALLY_SUBMERGED"
            }
            Self::FreestyleDidNotTouchWall => "FREESTYLE_DID_NOT_TOUCH_WALL",
            Self::BackstrokeSwimInViolationSupinePosition => {
                "BACKSTROKE_SWIM_IN_VIOLATION_SUPINE_POSITION"
            }
            Self::BackstrokeSwimInViolationBodyTotallyUnderWater => {
                "BACKSTROKE_SWIM_IN_VIOLATION_BODY_TOTALLY_UNDER_WATER"
            }
            Self::BackstrokeTurnNotOnBackAfterLeaveWall => {
                "BACKSTROKE_TURN_NOT_ON_BACK_AFTER_LEAVE_WALL"
            }
            Self::BackstrokeTurnNotInitiatedImmediately => {
                "BACKSTROKE_TURN_NOT_INITIATED_IMMEDIATELY"
            }
            Self::BackstrokeFinishNotOnBack => "BACKSTROKE_FINISH_NOT_ON_BACK",
            Self::BreaststrokeLongSwimBackToShoulder => "BREASTSTROKE_LONG_SWIM_BACK_TO_SHOULDER",
            Self::BreaststrokeLongSwimBiteLegsOver1Time => {
                "BREASTSTROKE_LONG_SWIM_BITE_LEGS_OVER_1_TIME"
            }
            Self::BreaststrokeLongSwimHeadExposed => "BREASTSTROKE_LONG_SWIM_HEAD_EXPOSED",
            Self::BreaststrokeHandsNotPushedFromBreast => {
                "BREASTSTROKE_HANDS_NOT_PUSHED_FROM_BREAST"
            }
            Self::BreaststrokeElbowsNotUnderWater => "BREASTSTROKE_ELBOWS_NOT_UNDER_WATER",
            Self::BreaststrokeHandsBeyondHipLine => "BREASTSTROKE_HANDS_BEYOND_HIP_LINE",
            Self::BreaststrokeHeadNotExposedEachCycle => "BREASTSTROKE_HEAD_NOT_EXPOSED_EACH_CYCLE",
            Self::BreaststrokeFeetNotTurnedOut => "BREASTSTROKE_FEET_NOT_TURNED_OUT",
            Self::BreaststrokeDownwardButterflyKick => "BREASTSTROKE_DOWNWARD_BUTTERFLY_KICK",
            Self::BreaststrokeSwimInViolationBodyMustSupine => {
                "BREASTSTROKE_SWIM_IN_VIOLATION_BODY_MUST_SUPINE"
            }
            Self::BreaststrokeSwimInViolationActionCycleNotOneHandOneLeg => {
                "BREASTSTROKE_SWIM_IN_VIOLATION_ACTION_CYCLE_NOT_ONE_HAND_ONE_LEG"
            }
            Self::BreaststrokeSwimInViolationBothArmsShoulderActionDifferent => {
                "BREASTSTROKE_SWIM_IN_VIOLATION_BOTH_ARMS_SHOULDER_ACTION_DIFFERENT"
            }
            Self::BreaststrokeSwimInViolationLegsNotSameLevel => {
                "BREASTSTROKE_SWIM_IN_VIOLATION_LEGS_NOT_SAME_LEVEL"
            }
            Self::BreaststrokeSwimInViolationLegsSwitchPosition => {
                "BREASTSTROKE_SWIM_IN_VIOLATION_LEGS_SWITCH_POSITION"
            }
            Self::BreaststrokeSwimInViolationElbowOutOfWater => {
                "BREASTSTROKE_SWIM_IN_VIOLATION_ELBOW_OUT_OF_WATER"
            }
            Self::BreaststrokeSwimInViolationBothArmsShoulderActionNotSameLevel => {
                "BREASTSTROKE_SWIM_IN_VIOLATION_BOTH_ARMS_SHOULDER_ACTION_NOT_SAME_LEVEL"
            }
            Self::BreaststrokeSwimInViolationHandsNotExtendedFromChest => {
                "BREASTSTROKE_SWIM_IN_VIOLATION_HANDS_NOT_EXTENDED_FROM_CHEST"
            }
            Self::BreaststrokeSwimInViolationRiseOrDepressionAfterOneLeg => {
                "BREASTSTROKE_SWIM_IN_VIOLATION_RISE_OR_DEPRESSION_AFTER_ONE_LEG"
            }
            Self::BreaststrokeSwimInViolationLegsNotExtendedFromWater => {
                "BREASTSTROKE_SWIM_IN_VIOLATION_LEGS_NOT_EXTENDED_FROM_WATER"
            }
            Self::ButterflySwimInViolationBothArmsShoulderNotBothShoulderAction => {
                "BUTTERFLY_SWIM_IN_VIOLATION_BOTH_ARMS_SHOULDER_NOT_BOTH_SHOULDER_ACTION"
            }
            Self::ButterflySwimInViolationBothArmsShoulderNotShoulderAction => {
                "BUTTERFLY_SWIM_IN_VIOLATION_BOTH_ARMS_SHOULDER_NOT_SHOULDER_ACTION"
            }
            Self::ButterflySwimInViolationSupinePosition => {
                "BUTTERFLY_SWIM_IN_VIOLATION_SUPINE_POSITION"
            }
            Self::ButterflySwimInViolationLegsActionDifferent => {
                "BUTTERFLY_SWIM_IN_VIOLATION_LEGS_ACTION_DIFFERENT"
            }
            Self::ButterflySwimInViolationLegsSwitchSwim => {
                "BUTTERFLY_SWIM_IN_VIOLATION_LEGS_SWITCH_SWIM"
            }
            Self::ButterflySwimInViolationLegsButterflyAction => {
                "BUTTERFLY_SWIM_IN_VIOLATION_LEGS_BUTTERFLY_ACTION"
            }
            Self::ButterflySwimInViolationBodyTotallyUnderWater => {
                "BUTTERFLY_SWIM_IN_VIOLATION_BODY_TOTALLY_UNDER_WATER"
            }
            Self::ButterflyMoreThanOneArmPullUnderwater => {
                "BUTTERFLY_MORE_THAN_ONE_ARM_PULL_UNDERWATER"
            }
            Self::IndividualMedleySwimInViolationNotFollowOrder => {
                "INDIVIDUAL_MEDLEY_SWIM_IN_VIOLATION_NOT_FOLLOW_ORDER"
            }
            Self::IndividualMedleySwimInViolationMixedTechnique => {
                "INDIVIDUAL_MEDLEY_SWIM_IN_VIOLATION_MIXED_TECHNIQUE"
            }
            Self::MedleyRelaySwimInViolationNotFollowOrder => {
                "MEDLEY_RELAY_SWIM_IN_VIOLATION_NOT_FOLLOW_ORDER"
            }
            Self::MedleyFreestyleKickBeforeReturnProne => {
                "MEDLEY_FREESTYLE_KICK_BEFORE_RETURN_PRONE"
            }
            Self::FreestyleTurningViolationBodyNotTouchPool => {
                "FREESTYLE_TURNING_VIOLATION_BODY_NOT_TOUCH_POOL"
            }
            Self::FreestyleTurningViolationHeadNotLeaveWater => {
                "FREESTYLE_TURNING_VIOLATION_HEAD_NOT_LEAVE_WATER"
            }
            Self::BackstrokeTurningViolationDoubleArmSwim => {
                "BACKSTROKE_TURNING_VIOLATION_DOUBLE_ARM_SWIM"
            }
            Self::BackstrokeTurningViolationSupinePosition => {
                "BACKSTROKE_TURNING_VIOLATION_SUPINE_POSITION"
            }
            Self::BackstrokeTurningViolationBodyNotTouchPool => {
                "BACKSTROKE_TURNING_VIOLATION_BODY_NOT_TOUCH_POOL"
            }
            Self::BreaststrokeTurningViolationBothHandsNotTouchPool => {
                "BREASTSTROKE_TURNING_VIOLATION_BOTH_HANDS_NOT_TOUCH_POOL"
            }
            Self::BreaststrokeTurningViolationBodyNotTouchPool => {
                "BREASTSTROKE_TURNING_VIOLATION_BODY_NOT_TOUCH_POOL"
            }
            Self::BreaststrokeTurningViolationSupinePosition => {
                "BREASTSTROKE_TURNING_VIOLATION_SUPINE_POSITION"
            }
            Self::BreaststrokeTurningViolationDoubleLegSwim => {
                "BREASTSTROKE_TURNING_VIOLATION_DOUBLE_LEG_SWIM"
            }
            Self::BreaststrokeTurningViolationHeadNotExposedWater => {
                "BREASTSTROKE_TURNING_VIOLATION_HEAD_NOT_EXPOSED_WATER"
            }
            Self::ButterflyTurningViolationSingleArmSwim => {
                "BUTTERFLY_TURNING_VIOLATION_SINGLE_ARM_SWIM"
            }
            Self::ButterflyTurningViolationSupinePosition => {
                "BUTTERFLY_TURNING_VIOLATION_SUPINE_POSITION"
            }
            Self::ButterflyTurningViolationHeadNotExposedWater => {
                "BUTTERFLY_TURNING_VIOLATION_HEAD_NOT_EXPOSED_WATER"
            }
            Self::ButterflyTurningViolationSwimHandUnderWater => {
                "BUTTERFLY_TURNING_VIOLATION_SWIM_HAND_UNDER_WATER"
            }
            Self::ButterflyTurningViolationBodyNotTouchPool => {
                "BUTTERFLY_TURNING_VIOLATION_BODY_NOT_TOUCH_POOL"
            }
            Self::MedleyTurningViolationBodyNotTouchPool => {
                "MEDLEY_TURNING_VIOLATION_BODY_NOT_TOUCH_POOL"
            }
            Self::MedleyTurningViolationHeadNotExposedWater => {
                "MEDLEY_TURNING_VIOLATION_HEAD_NOT_EXPOSED_WATER"
            }
            Self::MedleyTurningViolationSupinePosition => {
                "MEDLEY_TURNING_VIOLATION_SUPINE_POSITION"
            }
            Self::MedleyTurningViolationSingleArmSwim => "MEDLEY_TURNING_VIOLATION_SINGLE_ARM_SWIM",
            Self::MedleyTurningViolationFreestyleRollFlip => {
                "MEDLEY_TURNING_VIOLATION_FREESTYLE_ROLL_FLIP"
            }
            Self::IncompleteDistance => "INCOMPLETE_DISTANCE",
            Self::LaneDeviation => "LANE_DEVIATION",
            Self::Interference => "INTERFERENCE",
            Self::LaneRopePulling => "LANE_ROPE_PULLING",
            Self::WalkingOnBottom => "WALKING_ON_BOTTOM",
            Self::StandingOnBottom => "STANDING_ON_BOTTOM",
            Self::FinishNoTouch => "FINISH_NO_TOUCH",
            Self::FinishSingleArmSwim => "FINISH_SINGLE_ARM_SWIM",
            Self::FinishSupinePosition => "FINISH_SUPINE_POSITION",
            Self::RelayEarlyTakeoff => "RELAY_EARLY_TAKEOFF",
            Self::RelayIllegalEntry => "RELAY_ILLEGAL_ENTRY",
            Self::RelayOrderViolation => "RELAY_ORDER_VIOLATION",
            Self::RelayNotInOrderListed => "RELAY_NOT_IN_ORDER_LISTED",
            Self::RelayExchangeNotFromPlatform => "RELAY_EXCHANGE_NOT_FROM_PLATFORM",
            Self::RelayReenteredWaterBeforeFinish => "RELAY_REENTERED_WATER_BEFORE_FINISH",
            Self::FailedLeavePoolSoonAfterFinish => "FAILED_LEAVE_POOL_SOON_AFTER_FINISH",
            Self::PaceMakingDeviceOrPlan => "PACE_MAKING_DEVICE_OR_PLAN",
            Self::UnauthorizedEntryDuringRace => "UNAUTHORIZED_ENTRY_DURING_RACE",
            Self::IllegalSwimmear => "ILLEGAL_SWIMMEAR",
            Self::IllegalEquipment => "ILLEGAL_EQUIPMENT",
            Self::AdvertisingViolation => "ADVERTISING_VIOLATION",
            Self::DelayOfGame => "DELAY_OF_GAME",
            Self::Disobedience => "DISOBEDIENCE",
            Self::Misconduct => "MISCONDUCT",
            Self::CallRoomAbsence => "CALL_ROOM_ABSENCE",
            Self::UnauthorizedEntry => "UNAUTHORIZED_ENTRY",
            Self::AnyBodyTouchBottom => "ANY_BODY_TOUCH_BOTTOM",
            Self::BreaststrokeSwimInViolationMaxTurnAngleNotReach90Degrees => {
                "BREASTSTROKE_SWIM_IN_VIOLATION_MAX_TURN_ANGLE_NOT_REACH_90_DEGREES"
            }
            Self::FreestyleSwimInNotProne => "FREESTYLE_SWIM_IN_NOT_PRONE",
            Self::NoFoul => "NO_FOUL",
            Self::Abstain => "ABSTAIN",
            Self::OtherFoul => "OTHER_FOUL",
        }
    }

    /// 通过按位与判断指定职位是否可以提交该类型的犯规
    pub const fn can_be_recorded_by(self, position: VolunteerPositionEnm) -> bool {
        (self.permissions() & position.permissions()) != 0
    }
}
