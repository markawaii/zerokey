export type Headset={id:string;name:string;access_ok:boolean};
export type Reading<T>={value:T;observed_at:number};
export type HeadsetStatus={powered:Reading<boolean>|null;battery:Reading<number>|null;charging:Reading<boolean>|null;muted:Reading<boolean>|null;monitoring:Reading<boolean>|null;surround:Reading<boolean>|null;game_attenuation:Reading<number>|null;chat_attenuation:Reading<number>|null};
export type HeadsetSnapshot={connection:'checking'|'connected'|'no_response'|'disconnected'|'error';status:HeadsetStatus;error:{code:string;detail:string}|null;last_response_at:number|null;sampled_at:number;can_undo_surround:boolean;surround_control_available:boolean};
export const demoHeadset:Headset={id:'preview-headset',name:'HyperX Cloud Flight S',access_ok:true};
export function freshValue<T>(reading:Reading<T>|null|undefined,time:number):T|null {
 return reading&&time-reading.observed_at<=90_000?reading.value:null;
}
export function demoHeadsetSnapshot():HeadsetSnapshot {
 const time=Date.now();const reading=<T>(value:T):Reading<T>=>({value,observed_at:time});
 return {connection:'connected',can_undo_surround:false,surround_control_available:true,status:{powered:reading(true),battery:reading(75),charging:reading(false),muted:reading(false),monitoring:reading(true),surround:reading(false),game_attenuation:reading(0),chat_attenuation:reading(-10)},error:null,last_response_at:time,sampled_at:time};
}
export function headsetConnectionLabel(snapshot:HeadsetSnapshot|null,time:number):string {
 if(!snapshot||snapshot.connection==='checking')return 'Conectando con el receptor…';
 if(snapshot.connection==='disconnected')return 'Receptor desconectado';
 if(snapshot.connection==='error')return snapshot.error?.code==='permission'?'Se necesita acceso USB':'No se pudo leer el receptor';
 if(snapshot.connection==='no_response')return 'Audífono sin respuesta';
 const powered=freshValue(snapshot.status.powered,time);
 return powered===false?'Audífono apagado':powered===true?'Audífono conectado':'Receptor conectado';
}
export function headsetErrorLabel(code:string):string {
 return ({permission:'Se necesita acceso USB',transport:'No se pudo leer el receptor',protocol:'El receptor no pudo completar la consulta',ambiguous:'Vuelve a seleccionar el receptor',disconnected:'Receptor desconectado'} as Record<string,string>)[code]??'No se pudo leer el receptor';
}
export type AudioEndpoint={id:string;name:string;direction:'input'|'output';volume:number;muted:boolean;writable:boolean;channels?:string[]};
export type AudioError={code:string;detail:string};
export type HeadsetAudioState={outputs:AudioEndpoint[];inputs:AudioEndpoint[];error:AudioError|null};
export type HeadsetAudioChange={endpoint:string;action:{kind:'volume';percent:number}|{kind:'mute';muted:boolean}};
export function demoHeadsetAudio():HeadsetAudioState {
 return {outputs:[{id:'preview-output',name:'HyperX Cloud Flight S',direction:'output',volume:65,muted:false,writable:true,channels:['front-left','front-right']}],inputs:[{id:'preview-input',name:'HyperX Cloud Flight S',direction:'input',volume:80,muted:false,writable:true}],error:null};
}
export function audioErrorLabel(code:string):string {
 return ({unsupported:'Los controles de audio están disponibles en Linux',missing_pactl:'Falta el componente de control de audio',disconnected:'El sistema no tiene entradas o salidas para este receptor',selection:'El dispositivo de audio cambió. Vuelve a leer sus ajustes.',range:'El volumen debe estar entre 0 y 100',unconfirmed:'El sistema no confirmó el cambio de audio'} as Record<string,string>)[code]??'No se pudo consultar el servicio de audio';
}

export type HardwareChange={kind:'surround';enabled:boolean}|{kind:'undo_surround'};
export function hardwareErrorLabel(code:string):string {
 return ({unsupported:'La escritura de 7.1 todavía no está validada para esta unidad.',restored:'El cambio de 7.1 falló. Se restauró el estado anterior.',rollback_failed:'No se pudo confirmar ni restaurar el 7.1. Actualiza y vuelve a intentar deshacer.',unconfirmed:'El receptor no confirmó el cambio de 7.1.',disconnected:'Enciende el audífono seleccionado para cambiar el 7.1.',session:'La sesión del audífono cambió. Vuelve a seleccionarlo.',no_undo:'No hay un cambio de 7.1 para deshacer en esta conexión.',busy:'Hay un cambio del audífono en curso.'} as Record<string,string>)[code]??'No se pudo cambiar el 7.1 del audífono.';
}

export const EQ_FREQUENCIES=[60,250,1000,4000,8000,16000];
export type DspConfig={balance:number;bands:number[]};
export type DspProfile={id:string;name:string;config:DspConfig;builtin:boolean};
export type DspState={config:DspConfig;selected_profile:string|null;profiles:DspProfile[];enabled:boolean;available:boolean;streams:number;error:AudioError|null};
export type DspChange={kind:'config';config:DspConfig}|{kind:'enable';enabled:boolean;endpoint?:string}|{kind:'load_profile';profile:string}|{kind:'save_profile';name:string}|{kind:'delete_profile';profile:string};
export function demoDspState():DspState {
 const profiles:DspProfile[]=[{id:'flat',name:'Plano',config:{balance:0,bands:[0,0,0,0,0,0]},builtin:true},{id:'bass',name:'Graves',config:{balance:0,bands:[4,2,0,-1,0,0]},builtin:true},{id:'voice',name:'Voz',config:{balance:0,bands:[-3,-2,2,3,0,-1]},builtin:true}];
 return {config:structuredClone(profiles[0].config),selected_profile:'flat',profiles,enabled:false,available:true,streams:0,error:null};
}
export function dspErrorLabel(code:string):string {
 return ({profiles:'No se pudieron guardar o leer los perfiles.',profile_name:'Usa un nombre único de hasta 40 caracteres.',profile_limit:'Puedes guardar hasta 20 perfiles.',dsp_range:'El balance o la ecualización están fuera de rango.',dsp_unconfirmed:'No se pudo confirmar el ajuste de sonido.',dsp_restore:'El procesamiento se detuvo porque no pudo restaurar sus ajustes.',dsp_route:'No se pudo aplicar el procesamiento a una aplicación.',stereo:'Selecciona una salida estéreo del audífono.',missing_pipewire:'Se necesita PipeWire para procesar el audio.',disconnected:'El audífono se desconectó. El procesamiento se desactivó.',selection:'La salida de audio cambió. Vuelve a seleccionarla.',unsupported:'El procesamiento está disponible en Linux con PipeWire.'} as Record<string,string>)[code]??'No se pudo iniciar o actualizar el procesamiento de audio.';
}
