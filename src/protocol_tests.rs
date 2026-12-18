use super::*;
use tokio_tungstenite::tungstenite::protocol::Role;
async fn replay(frames: usize, how: &str) -> Result<String, String> {
    let (a, b) = tokio::io::duplex(65536);
    let mut client = WebSocketStream::from_raw_socket(a, Role::Client, None).await;
    let mut server = WebSocketStream::from_raw_socket(b, Role::Server, None).await;
    let (tx, mut rx) = tokio::sync::mpsc::channel(64);
    let produce = async move {
        for _ in 0..frames {
            tx.send(Packet::Audio(vec![0; 3200])).await.unwrap()
        }
        if how != "cancel" {
            tx.send(Packet::End).await.unwrap();
        }
    };
    let service = async move {
        if how == "cancel" {
            return;
        }
        let mut seen = 0;
        loop {
            let v = event(&mut server).await.unwrap();
            if v["event"] == "end" {
                break;
            }
            assert_eq!(v["event"], "audio_input");
            assert_eq!(
                STANDARD.decode(v["audio"].as_str().unwrap()).unwrap().len(),
                3200
            );
            seen += 1;
            if seen % 100 == 1 {
                server
                    .send(Message::text(
                        r#"{"event":"transcript.partial","text":"Never commit this"}"#,
                    ))
                    .await
                    .unwrap()
            }
        }
        assert_eq!(seen, frames);
        if how == "error" {
            server
                .send(Message::text(r#"{"event":"error","status_code":429}"#))
                .await
                .unwrap();
            return;
        }
        if how == "drop" {
            return;
        }
        for (i, t) in [(1, "mat bhejna."), (0, "File abhi")] {
            if i == 0 && how == "gap" {
                continue;
            }
            server
                .send(Message::text(
                    json!({"event":"transcript.final","utterance_idx":i,"text":t}).to_string(),
                ))
                .await
                .unwrap();
        }
        server
            .send(Message::text(
                r#"{"event":"session.end","total_utterances":2}"#,
            ))
            .await
            .unwrap();
    };
    let (result, _, _) = tokio::join!(exchange(&mut client, &mut rx), produce, service);
    result
}
#[tokio::test]
async fn thirty_minutes_bounded_queue() {
    assert_eq!(replay(18000, "ok").await.unwrap(), "File abhi mat bhejna.")
}
#[tokio::test]
async fn fail_closed_on_incomplete_or_broken_stream() {
    for mode in ["gap", "drop", "error", "cancel"] {
        assert!(replay(3, mode).await.is_err())
    }
}
#[test]
fn only_finished_english() {
    let v = |s: &str, reason: &str| json!({"choices":[{"message":{"content":s},"finish_reason":reason}]});
    assert!(output(&v("अभी नहीं", "stop"), 3).is_err());
    assert!(output(&v("Please send", "length"), 3).is_err());
    assert!(output(&v("", "stop"), 3).is_err());
    assert_eq!(
        output(&v("1. Potatoes\n2. Eggplant", "stop"), 3).unwrap(),
        "1. Potatoes\n2. Eggplant"
    );
    assert!(output(&v("अभी नहीं", "stop"), 4).is_ok());
    assert!(instruction(3, 0).contains("AM or PM"));
    assert!(instruction(3, 0).contains("negation"));
}
