use super::types::a2l_project::A2lProject;

pub trait A2lBackend {
    fn parse_project(&self, content: &str) -> Result<A2lProject, String>;
    fn check_project(&self, content: &str) -> Result<Vec<String>, String>;
    fn merge_projects(
        &self,
        a_content: &str,
        b_content: &str,
        overwrite: bool,
    ) -> Result<String, String>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct DanielTA2lBackend;

impl A2lBackend for DanielTA2lBackend {
    fn parse_project(&self, content: &str) -> Result<A2lProject, String> {
        super::danielt::parse_project(content)
    }

    fn check_project(&self, content: &str) -> Result<Vec<String>, String> {
        a2ltool::check_string(content, false)
    }

    fn merge_projects(
        &self,
        a_content: &str,
        b_content: &str,
        overwrite: bool,
    ) -> Result<String, String> {
        super::danielt::merge_projects(a_content, b_content, overwrite)
    }
}
