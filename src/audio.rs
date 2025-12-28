use rodio::{
    Sink,
    OutputStream
};

pub struct Audio {
    sink: Sink,
    _stream: OutputStream,
    playing: std::cell::Cell<bool>
}

impl Audio {
    pub fn new() -> Result<Audio, String> {
        let (stream, stream_handle) = OutputStream::try_default().map_err(|e| e.to_string())?; 
        
        let sink =  Sink::try_new(&stream_handle).map_err(|e| e.to_string())?; 

        sink.append(rodio::source::SineWave::new(440));
        sink.pause();
        
        Ok(Audio { 
            sink, 
            _stream: stream, 
            playing: std::cell::Cell::new(false) 
        })
    }

    pub fn play(&self) {
        if !self.playing.get(){
            self.sink.play();
            self.playing.set(true);
        }
        
    }

    pub fn pause(&self) {
        if self.playing.get(){
            self.sink.pause();
            self.playing.set(false);
        }
    }
}