#include <gst/app/gstappsink.h>
#include <gst/video/video.h>

GST_PLUGIN_STATIC_DECLARE(coreelements);
GST_PLUGIN_STATIC_DECLARE(autodetect);
GST_PLUGIN_STATIC_DECLARE(app);
GST_PLUGIN_STATIC_DECLARE(typefindfunctions);
GST_PLUGIN_STATIC_DECLARE(playback);
GST_PLUGIN_STATIC_DECLARE(isomp4);
GST_PLUGIN_STATIC_DECLARE(libav);
GST_PLUGIN_STATIC_DECLARE(audioconvert);
GST_PLUGIN_STATIC_DECLARE(audioresample);
GST_PLUGIN_STATIC_DECLARE(volume);
GST_PLUGIN_STATIC_DECLARE(videoconvertscale);

#if defined(_WIN32)
GST_PLUGIN_STATIC_DECLARE(directsound);
#elif defined(__APPLE__)
GST_PLUGIN_STATIC_DECLARE(osxaudio);
#else
GST_PLUGIN_STATIC_DECLARE(alsa);
#endif

typedef struct {
    GstElement *pipeline;
    GstAppSink *sink;
    GstBus *bus;
    char *error;
    gboolean ended;
    gboolean preroll;
    double rate;
} RetGuiVideo;

typedef void (*FrameCallback)(void *user, const guint8 *pixels, gint width, gint height, gint stride);

int retgui_video_init(void) {
    if (!gst_init_check(NULL, NULL, NULL)) {
        return 0;
    }
    GST_PLUGIN_STATIC_REGISTER(coreelements);
    GST_PLUGIN_STATIC_REGISTER(autodetect);
    GST_PLUGIN_STATIC_REGISTER(app);
    GST_PLUGIN_STATIC_REGISTER(typefindfunctions);
    GST_PLUGIN_STATIC_REGISTER(playback);
    GST_PLUGIN_STATIC_REGISTER(isomp4);
    GST_PLUGIN_STATIC_REGISTER(libav);
    GST_PLUGIN_STATIC_REGISTER(audioconvert);
    GST_PLUGIN_STATIC_REGISTER(audioresample);
    GST_PLUGIN_STATIC_REGISTER(volume);
    GST_PLUGIN_STATIC_REGISTER(videoconvertscale);
#if defined(_WIN32)
    GST_PLUGIN_STATIC_REGISTER(directsound);
#elif defined(__APPLE__)
    GST_PLUGIN_STATIC_REGISTER(osxaudio);
#else
    GST_PLUGIN_STATIC_REGISTER(alsa);
#endif
    GstRegistry *registry = gst_registry_get();
    return gst_registry_check_feature_version(registry, "avdec_h264", 1, 0, 0) &&
           gst_registry_check_feature_version(registry, "avdec_aac", 1, 0, 0);
}

RetGuiVideo *retgui_video_open(const char *path) {
    gchar *uri = gst_filename_to_uri(path, NULL);
    GstElement *pipeline = gst_element_factory_make("playbin", NULL);
    GstElement *sink = gst_element_factory_make("appsink", NULL);
    GstElement *audio = gst_element_factory_make("autoaudiosink", NULL);
    if (!uri || !pipeline || !sink || !audio) {
        g_free(uri);
        if (pipeline) gst_object_unref(pipeline);
        if (sink) gst_object_unref(sink);
        if (audio) gst_object_unref(audio);
        return NULL;
    }

    gst_object_ref_sink(pipeline);
    gst_object_ref_sink(sink);
    gst_object_ref_sink(audio);
    GstCaps *caps = gst_caps_from_string("video/x-raw,format=RGBA,pixel-aspect-ratio=1/1");
    gst_app_sink_set_caps(GST_APP_SINK(sink), caps);
    gst_caps_unref(caps);
    g_object_set(sink, "max-buffers", 1u, "drop", TRUE, "wait-on-eos", FALSE, NULL);
    g_object_set(pipeline, "uri", uri, "video-sink", sink, "audio-sink", audio, NULL);
    gst_object_unref(audio);
    g_free(uri);

    RetGuiVideo *video = g_new0(RetGuiVideo, 1);
    video->pipeline = pipeline;
    video->sink = GST_APP_SINK(sink);
    video->bus = gst_element_get_bus(pipeline);
    video->preroll = TRUE;
    video->rate = 1.0;
    if (gst_element_set_state(pipeline, GST_STATE_PAUSED) == GST_STATE_CHANGE_FAILURE) {
        video->error = g_strdup("Could not start the GStreamer pipeline");
    }
    return video;
}

void retgui_video_close(RetGuiVideo *video) {
    gst_element_set_state(video->pipeline, GST_STATE_NULL);
    gst_object_unref(video->bus);
    gst_object_unref(video->sink);
    gst_object_unref(video->pipeline);
    g_free(video->error);
    g_free(video);
}

int retgui_video_set_rate(RetGuiVideo *video, double rate, gint64 ns) {
    if (gst_element_seek(video->pipeline, rate, GST_FORMAT_TIME, GST_SEEK_FLAG_FLUSH | GST_SEEK_FLAG_ACCURATE,
                         GST_SEEK_TYPE_SET, ns, GST_SEEK_TYPE_NONE, GST_CLOCK_TIME_NONE)) {
        video->rate = rate;
        video->ended = FALSE;
        video->preroll = TRUE;
        return TRUE;
    }
    return FALSE;
}

void retgui_video_seek(RetGuiVideo *video, gint64 ns) {
    retgui_video_set_rate(video, video->rate, ns);
}

void retgui_video_play(RetGuiVideo *video, int playing) {
    if (video->error) return;
    if (playing && video->ended) {
        retgui_video_seek(video, 0);
    }
    gst_element_set_state(video->pipeline, playing ? GST_STATE_PLAYING : GST_STATE_PAUSED);
}

void retgui_video_volume(RetGuiVideo *video, double volume) {
    g_object_set(video->pipeline, "volume", volume, NULL);
}

const char *retgui_video_poll(RetGuiVideo *video, double *position, double *duration,
                              int *playing, int *pending, double *frame_rate, FrameCallback callback, void *user) {
    GstMessage *message;
    while ((message = gst_bus_pop(video->bus))) {
        switch (GST_MESSAGE_TYPE(message)) {
            case GST_MESSAGE_ERROR: {
                GError *error = NULL;
                gst_message_parse_error(message, &error, NULL);
                g_free(video->error);
                video->error = g_strdup(error->message);
                g_error_free(error);
                gst_element_set_state(video->pipeline, GST_STATE_NULL);
                break;
            }
            case GST_MESSAGE_EOS:
                video->ended = TRUE;
                gst_element_set_state(video->pipeline, GST_STATE_PAUSED);
                break;
            default:
                break;
        }
        gst_message_unref(message);
    }
    if (video->error) return video->error;

    GstState current, target;
    GstStateChangeReturn state = gst_element_get_state(video->pipeline, &current, &target, 0);
    *playing = !video->ended && (target == GST_STATE_PLAYING ||
                                (target == GST_STATE_VOID_PENDING && current == GST_STATE_PLAYING));
    *pending = state == GST_STATE_CHANGE_ASYNC;
    gint64 ns;
    if (gst_element_query_position(video->pipeline, GST_FORMAT_TIME, &ns)) *position = (double)ns / GST_SECOND;
    if (gst_element_query_duration(video->pipeline, GST_FORMAT_TIME, &ns)) *duration = (double)ns / GST_SECOND;
    if (video->ended) *position = *duration;

    /* Pulling a regular sample discards the appsink's preroll buffer. */
    GstSample *sample = video->preroll ? gst_app_sink_try_pull_preroll(video->sink, 0) : NULL;
    if (!sample && current == GST_STATE_PLAYING) sample = gst_app_sink_try_pull_sample(video->sink, 0);
    if (sample) {
        video->preroll = FALSE;
        GstVideoInfo info;
        GstVideoFrame frame;
        if (gst_video_info_from_caps(&info, gst_sample_get_caps(sample)) &&
            gst_video_frame_map(&frame, &info, gst_sample_get_buffer(sample), GST_MAP_READ)) {
            if (GST_VIDEO_INFO_FPS_D(&info) > 0) {
                *frame_rate = (double)GST_VIDEO_INFO_FPS_N(&info) / GST_VIDEO_INFO_FPS_D(&info);
            }
            callback(user, GST_VIDEO_FRAME_PLANE_DATA(&frame, 0), GST_VIDEO_FRAME_WIDTH(&frame),
                     GST_VIDEO_FRAME_HEIGHT(&frame), GST_VIDEO_FRAME_PLANE_STRIDE(&frame, 0));
            gst_video_frame_unmap(&frame);
        }
        gst_sample_unref(sample);
    }
    return NULL;
}
