use std::io::{BufRead, BufReader, Read};
use std::process::Child;
use std::sync::mpsc::Sender;
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputStream {
    Stdout,
    Stderr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputEvent {
    pub stream: OutputStream,
    pub line: String,
}

pub fn capture_output(child: &mut Child, sender: Sender<OutputEvent>) {
    if let Some(stdout) = child.stdout.take() {
        spawn_reader(stdout, OutputStream::Stdout, sender.clone());
    }
    if let Some(stderr) = child.stderr.take() {
        spawn_reader(stderr, OutputStream::Stderr, sender);
    }
}

fn spawn_reader<R>(reader: R, stream: OutputStream, sender: Sender<OutputEvent>)
where
    R: Read + Send + 'static,
{
    thread::spawn(move || {
        let buffered = BufReader::new(reader);
        for line in buffered.lines() {
            match line {
                Ok(line) => {
                    if sender.send(OutputEvent { stream, line }).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });
}
