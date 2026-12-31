use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FzuCollegeEnm {
    SchoolOfElectricalEngineeringAndAutomation,
    SchoolOfMechanicalEngineeringAndAutomation,
    SchoolOfMathematicsAndStatistics,
    SchoolOfChemicalEngineering,
    SchoolOfCivilEngineering,
    SchoolOfEnvironmentalAndSafetyEngineering,
    SchoolOfEconomicsAndManagement,
    SchoolOfBiologicalSciencesAndEngineering,
    SchoolOfForeignChineseLanguages,
    SchoolOfComputerAndBigDataIncludeSchoolOfSoftwareIncludeSchoolOfArtificialIntelligence, // 伟大的计院
    SchoolOfPhysicsAndInformationEngineeringAndSchoolOfMicroelectronics,
    SchoolOfChemistry,
    SchoolOfArchitectureAndUrbanRuralPlanning,
    ZijinAddressAndSchoolOfMining,
    XiamenAcademyOfArtsAndCrafts,
    SchoolOfMaterialsScienceAndEngineering,
    SchoolOfLaw,
    ZhichengCollege,
    SchoolOfAdvancedManufacturingAndOceanCollege,
    SchoolOfContinuingEducation,
    SchoolOfMarxism,
    FacultyOfHumanitiesAndSocialSciences,
    MaynoothInternationalSchoolOfEngineering,
    MedicalCollegeOfFzu, // 女朋友的学院
    FutureMembraneTechnologyInstitute,
    InterdisciplinaryResearchInstituteOfMedicineAndEngineering,
    DepartmentOfPhysicalEducationAndResearch,
}

impl FzuCollegeEnm {
    pub const fn academy_name(self) -> &'static str {
        match self {
            Self::SchoolOfElectricalEngineeringAndAutomation => "电气工程与自动化学院",
            Self::SchoolOfMechanicalEngineeringAndAutomation => "机械工程及自动化学院",
            Self::SchoolOfMathematicsAndStatistics => "数学与统计学院",
            Self::SchoolOfChemicalEngineering => "化工学院",
            Self::SchoolOfCivilEngineering => "土木工程学院",
            Self::SchoolOfEnvironmentalAndSafetyEngineering => "环境与安全工程学院",
            Self::SchoolOfEconomicsAndManagement => "经济与管理学院",
            Self::SchoolOfBiologicalSciencesAndEngineering => "生物科学与工程学院",
            Self::SchoolOfForeignChineseLanguages => "外国语学院",
            Self::SchoolOfComputerAndBigDataIncludeSchoolOfSoftwareIncludeSchoolOfArtificialIntelligence => {
                "计算机与大数据学院（软件学院），人工智能学院"
            }
            Self::SchoolOfPhysicsAndInformationEngineeringAndSchoolOfMicroelectronics => {
                "物理与信息工程学院，微电子学院"
            }
            Self::SchoolOfChemistry => "化学学院",
            Self::SchoolOfArchitectureAndUrbanRuralPlanning => "建筑与城乡规划学院",
            Self::ZijinAddressAndSchoolOfMining => "紫金地址与矿业学院",
            Self::XiamenAcademyOfArtsAndCrafts => "厦门工艺美术学院",
            Self::SchoolOfMaterialsScienceAndEngineering => "材料科学与工程学院",
            Self::SchoolOfLaw => "法学院",
            Self::ZhichengCollege => "至诚学院",
            Self::SchoolOfAdvancedManufacturingAndOceanCollege => "先进制造学院与海洋学院",
            Self::SchoolOfContinuingEducation => "继续教育学院",
            Self::SchoolOfMarxism => "马克思主义学院",
            Self::FacultyOfHumanitiesAndSocialSciences => "人文社会科学学院",
            Self::MaynoothInternationalSchoolOfEngineering => "梅努斯国际工程学院",
            Self::MedicalCollegeOfFzu => "医学院",
            Self::FutureMembraneTechnologyInstitute => "未来技术学院",
            Self::InterdisciplinaryResearchInstituteOfMedicineAndEngineering => "医工交叉研究院",
            Self::DepartmentOfPhysicalEducationAndResearch => "体育教学研究部",
        }
    }
}
