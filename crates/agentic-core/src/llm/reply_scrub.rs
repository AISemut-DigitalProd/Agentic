use super::chat_reply::ChatReply;
use super::think_scrubber::ThinkScrubber;

pub fn scrub_reply(reply: &mut ChatReply) {
    let mut scrubber = ThinkScrubber::new();
    let mut cleaned = scrubber.feed(&reply.content);
    cleaned.push_str(&scrubber.flush());
    reply.content = cleaned;
}
