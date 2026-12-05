use super::*;
use parley_vous_core::write::{OutputMode, RenderFailed};

fn human(
    verbatim: bool,
    renderer: impl FnMut(&Value) -> Result<Option<String>, RenderFailed> + Send + Sync + 'static,
) -> (World, Run) {
    let mut w = world();
    let run = started_with_output(
        &mut w,
        &[],
        &Map::new(),
        OutputMode::human(verbatim, renderer),
    );
    (w, run)
}

fn text(w: &World, stream: StreamName) -> &str {
    std::str::from_utf8(w.streams.written(stream)).unwrap()
}

fn sample(verbatim: bool, rendered: &'static str) -> String {
    let (mut w, mut run) = human(verbatim, move |line| {
        Ok((line["event"] == "result").then(|| rendered.to_owned()))
    });
    emit(&mut w, &mut run, Route::Stdout, &result(7));
    assert_eq!(end(&mut w, &mut run, 0), 0);
    assert_eq!(
        events(&receipt(&w, &run)),
        ["receipt.head", "result", "end"]
    );
    text(&w, StreamName::Stdout).to_owned()
}

#[test]
fn pe12c_only_the_tools_prose_reaches_stdout() {
    assert_eq!(sample(false, "seven\n"), "seven\n");
}

#[test]
fn pe12d_verbatim_preserves_text() {
    assert_eq!(sample(true, "a"), "a");
}
#[test]
fn pe12e_verbatim_empty_is_silent() {
    assert_eq!(sample(true, ""), "");
}
#[test]
fn pe12h_ordinary_renderer_adds_a_newline() {
    assert_eq!(sample(false, "a"), "a\n");
}
#[test]
fn pe12i_ordinary_empty_is_one_newline() {
    assert_eq!(sample(false, ""), "\n");
}

fn failed_end(rendered_end: Option<String>) -> (String, String) {
    let (mut w, mut run) = human(true, move |line| {
        Ok(match line["event"].as_str() {
            Some("result") => Some("theme".into()),
            Some("end") => rendered_end.clone(),
            _ => None,
        })
    });
    emit(&mut w, &mut run, Route::Stdout, &result(7));
    let error = record(
        r#"{"event":"error","code":"app.failed","problem":"test","_schema":{"id":"parley-vous.error","version":"1.0.0"}}"#,
    );
    emit(&mut w, &mut run, Route::Stderr, &error);
    assert_eq!(end(&mut w, &mut run, 2), 2);
    assert_eq!(text(&w, StreamName::Stderr), "error app.failed: test\n");
    (
        text(&w, StreamName::Stdout).into(),
        run.started().place.path.clone(),
    )
}

#[test]
fn pe12f_verbatim_empty_failed_end_suppresses_note() {
    assert_eq!(failed_end(Some(String::new())).0, "theme");
}
#[test]
fn pe12g_null_failed_end_names_receipt() {
    let (out, path) = failed_end(None);
    assert_eq!(out, format!("themeend: status 2; receipt at {path}\n"));
}

#[test]
fn pe15b_failed_renderer_falls_back_and_result_precedes_warning() {
    let (mut w, mut run) = human(false, |line| {
        if line["event"] == "result" {
            Err(RenderFailed)
        } else {
            Ok(None)
        }
    });
    emit(&mut w, &mut run, Route::Stdout, &result(7));
    assert_eq!(end(&mut w, &mut run, 0), 0);
    assert!(text(&w, StreamName::Stdout).starts_with("result: {"));
    let records = receipt(&w, &run);
    assert_eq!(
        events(&records),
        ["receipt.head", "result", "warning", "end"]
    );
    assert_eq!(records[2]["code"], "human.renderer_failed");
    assert_eq!(records[3]["status"], 0);
}

#[test]
fn pe18e_failing_on_every_line_warns_once_and_stops_calling_renderer() {
    let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let invoked = calls.clone();
    let (mut w, mut run) = human(false, move |_| {
        invoked.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Err(RenderFailed)
    });
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    end(&mut w, &mut run, 0);
    assert_eq!(calls.load(std::sync::atomic::Ordering::Relaxed), 1);
    assert_eq!(
        text(&w, StreamName::Stderr)
            .matches("human.renderer_failed")
            .count(),
        1
    );
    assert_eq!(
        events(&receipt(&w, &run)),
        ["receipt.head", "warning", "result", "end"]
    );
}

#[test]
fn pe35j_default_and_custom_renderers_preserve_integer_digits() {
    let wide = "987654321098765432109876543210";
    let r = record(&format!(
        r#"{{"event":"result","n":{wide},"_schema":{{"id":"x.result","version":"1.0.0"}}}}"#
    ));
    for custom in [false, true] {
        let (mut w, mut run) = human(true, move |line| {
            Ok((custom && line["event"] == "result").then(|| line["n"].to_string()))
        });
        emit(&mut w, &mut run, Route::Stdout, &r);
        end(&mut w, &mut run, 0);
        let stdout = text(&w, StreamName::Stdout);
        if custom {
            assert_eq!(stdout, wide);
        } else {
            assert!(stdout.starts_with("result: {") && stdout.contains(wide));
        }
    }
}
