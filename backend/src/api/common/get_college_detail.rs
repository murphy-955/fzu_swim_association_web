use crate::api::response::ApiResponse;
use crate::enm::FzuCollegeEnm;
use crate::error::ApiError;
use axum::Json;
use std::collections::BTreeMap;

pub async fn get_college_detail(
) -> Result<Json<ApiResponse<BTreeMap<String, &'static str>>>, ApiError<()>> {
    use FzuCollegeEnm::*;

    let colleges = [
        SchoolOfElectricalEngineeringAndAutomation,
        SchoolOfMechanicalEngineeringAndAutomation,
        SchoolOfMathematicsAndStatistics,
        SchoolOfChemicalEngineering,
        SchoolOfCivilEngineering,
        SchoolOfEnvironmentalAndSafetyEngineering,
        SchoolOfEconomicsAndManagement,
        SchoolOfBiologicalSciencesAndEngineering,
        SchoolOfForeignChineseLanguages,
        SchoolOfComputerAndBigDataIncludeSchoolOfSoftwareIncludeSchoolOfArtificialIntelligence,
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
        MedicalCollegeOfFzu,
        FutureMembraneTechnologyInstitute,
        InterdisciplinaryResearchInstituteOfMedicineAndEngineering,
        DepartmentOfPhysicalEducationAndResearch,
    ];

    let map = colleges
        .into_iter()
        .map(|college| {
            let key = serde_json::to_value(college)
                .expect("FzuCollegeEnm 序列化为字符串")
                .as_str()
                .expect("FzuCollegeEnm 序列化为字符串")
                .to_owned();
            (key, college.academy_name())
        })
        .collect();

    Ok(Json(ApiResponse::success(vec![map])))
}
