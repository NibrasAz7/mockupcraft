use image::{Rgba, RgbaImage};
use mockupcraft::{JobDetails, JobSnapshot, Project, Studio};

#[test]
fn snapshot_keeps_selected_variant() {
    let mut project = Project::from_scene(Studio::default(), 0);
    project.duplicate_current("Lime");
    let mut live = project.current_scene();
    live.place(0, RgbaImage::from_pixel(10, 16, Rgba([2, 200, 3, 255])));
    let before = project.encode().unwrap();
    let mut details = JobDetails {
        name: "Drinks".into(),
        sku: "SKU-42".into(),
        revision: " ".into(),
        ..Default::default()
    };
    assert!(JobSnapshot::capture(&live, project.current_name(), details.clone()).is_err());
    details.revision = "03".into();
    let job = JobSnapshot::capture(&live, project.current_name(), details).unwrap();
    assert_eq!(before, project.encode().unwrap());
    project.select_variant(0);
    live.layers[0].image = None;
    assert_eq!(job.variant(), "Lime");
    assert_eq!(job.details().revision, "03");
    assert_eq!(job.scene().paper(0, 0.5, 0.5), [2, 200, 3]);
}
