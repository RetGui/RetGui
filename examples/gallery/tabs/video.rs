use retgui::ResourceId;
use retgui::elements::{Element, Video};
use retgui_builder::Component;

pub(super) struct VideoDemo;

impl Component<Video> for VideoDemo {
    type Message = ();

    fn view(&self) -> Video {
        let video = Video::from_url(
            "https://cdn.jsdelivr.net/gh/bower-media-samples/big-buck-bunny-1080p-30s@bbe70105f55cf103c25b92fe061a2ab28e9dd23a/video.mp4",
        );
        video.set_thumbnail(Some(ResourceId::StaticBytes(include_bytes!(
            "../big-buck-bunny-thumbnail.jpg"
        ))));
        video.set_frame_rate(Some(24.0));
        video.set_accessibility_label("Big Buck Bunny video player");
        video
    }

    fn update(&mut self, _: ()) {}
}
