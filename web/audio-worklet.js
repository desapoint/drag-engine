/* Device adapter only. Synthesis runs in a separate instance of the Rust wasm. */
class DragDsp extends AudioWorkletProcessor {
  constructor(options) {
    super();
    this.x = new WebAssembly.Instance(options.processorOptions.module).exports;
    if (options.processorOptions.model !== undefined) this.x.de_audio_model(sampleRate, options.processorOptions.model, options.processorOptions.exhaust);
    else if (options.processorOptions.civic) this.x.de_audio_civic(sampleRate, options.processorOptions.exhaust);
    else this.x.de_audio_init(sampleRate, options.processorOptions.kind);
    this.mix=options.processorOptions.mix??null;
    if(this.mix)this.x.de_audio_mix(...this.mix);
    this.pending = [];
    this.port.onmessage = ({data}) => {
      if (data.mix){this.mix=data.mix;this.x.de_audio_mix(...this.mix);}
      if (data.kind !== undefined) this.x.de_audio_init(sampleRate,data.kind);
      if (data.civicExhaust !== undefined) { this.pending.length=0; if(data.model !== undefined)this.x.de_audio_model(sampleRate,data.model,data.civicExhaust);else this.x.de_audio_civic(sampleRate,data.civicExhaust);if(this.mix)this.x.de_audio_mix(...this.mix); }
      if (data.frame) {
        if (this.pending.length >= 32) this.pending.shift();
        this.pending.push(data.frame);
      }
      if (data.silence) {this.pending.length=0;this.x.de_audio_update(0,0,0,0,0);if(this.x.de_audio_induction)this.x.de_audio_induction(0,0);if(this.x.de_audio_induction_mix)this.x.de_audio_induction_mix(1);}
    };
  }
  process(_, outputs) {
    const out = outputs[0]?.[0];
    if (!out) return true;
    while(this.pending.length) {
      const [rpm,load,slip,on,event,speed=0,kind=0,boost=0,mix=1]=this.pending.shift();
      if(this.x.de_audio_induction)this.x.de_audio_induction(kind,boost);
      if(this.x.de_audio_induction_mix)this.x.de_audio_induction_mix(mix);
      if(this.x.de_audio_update_with_speed) this.x.de_audio_update_with_speed(rpm,load,slip,on,event,speed);
      else this.x.de_audio_update(rpm,load,slip,on,event);
    }
    for(let offset=0;offset<out.length;offset+=2048) {
      const length=Math.min(2048,out.length-offset), ptr=this.x.de_audio_block(length);
      out.set(new Float32Array(this.x.memory.buffer,ptr,length),offset);
    }
    return true;
  }
}
registerProcessor('drag-dsp',DragDsp);
