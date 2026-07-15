use aviutl2::filter::{FilterConfigItemSliceExt, FilterConfigItems};

#[aviutl2::plugin(FilterPlugin)]
struct VoidAuf2;

#[aviutl2::filter::filter_config_items]
struct FilterConfig {
    #[track(name = "幅", range=1..=4096, step=1, default=1)]
    width: u32,
    #[track(name = "高さ", range=1..=4096, step=1, default=1)]
    height: u32,
    #[check(name = "最低限の音声を流す", default = true)]
    play_epsilon_audio: bool,
}

impl aviutl2::filter::FilterPlugin for VoidAuf2 {
    fn new(_info: aviutl2::common::AviUtl2Info) -> aviutl2::common::AnyResult<Self> {
        Ok(Self)
    }

    fn plugin_info(&self) -> aviutl2::filter::FilterPluginTable {
        aviutl2::filter::FilterPluginTable {
            name: "void.auf2".to_string(),
            label: Some("カスタムオブジェクト".to_string()),
            information: format!(
                "Object that does nothing / v{} / https://github.com/sevenc-nanashi/void.auf2",
                env!("CARGO_PKG_VERSION")
            ),

            flags: aviutl2::bitflag!(aviutl2::filter::FilterPluginFlags {
                video: true,
                audio: true,
                input: true,
            }),

            config_items: FilterConfig::to_config_items(),
        }
    }

    fn proc_video(
        &self,
        config: &[aviutl2::filter::FilterConfigItem],
        video: &mut aviutl2::filter::FilterProcVideo,
    ) -> aviutl2::common::AnyResult<()> {
        let config = config.to_struct::<FilterConfig>();

        let image_data = vec![0u8; (config.width * config.height * 4) as usize];
        video.set_image_data(&image_data, config.width, config.height);

        Ok(())
    }

    fn proc_audio(
        &self,
        config: &[aviutl2::filter::FilterConfigItem],
        audio: &mut aviutl2::filter::FilterProcAudio,
    ) -> aviutl2::common::AnyResult<()> {
        let config = config.to_struct::<FilterConfig>();
        let value = if config.play_epsilon_audio {
            f32::EPSILON
        } else {
            0.0
        };
        audio.set_sample_data(
            aviutl2::filter::AudioChannel::Left,
            &vec![value; audio.audio_object.sample_num as usize],
        );
        audio.set_sample_data(
            aviutl2::filter::AudioChannel::Right,
            &vec![value; audio.audio_object.sample_num as usize],
        );

        Ok(())
    }
}

aviutl2::register_filter_plugin!(VoidAuf2);
