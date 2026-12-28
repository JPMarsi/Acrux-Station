<script lang="ts">
  import { onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import logo from './Logo.png';

  type Slot = {name:string; local:boolean};
  type Room = {host:string; ip:string; mine:string; started:boolean; ips?:string[]; pocketqube?:Slot; flight?:Slot};
  const modes = ['Principal','Unirme','Solo esta PC'];
  const panels = [
    ['container','Container','Comandos y telemetría'],
    ['pocketqube','PocketQube','Sensores y gráficos'],
    ['flight','Flight Tracking','Mapa y orientación']
  ] as const;
  const id = crypto.randomUUID();
  let mode = 0;
  let isolated = false;
  let wifi = true;
  let code = '';
  let ip = '';
  let addresses = '';
  let lastRefresh = 0;
  let room:Room | null = null;
  let active = false;
  let busy = false;
  let error = '';
  let wanted = '';
  let timer:ReturnType<typeof setTimeout>;
  let revision = 0;
  let searching = false;
  $: ready = Boolean(room?.pocketqube && room?.flight);
  $: clean = code.toUpperCase().replace(/[\s-]/g,'');
  $: title = mode===2 ? (isolated?'Prueba local de PocketQube':'Tres ventanas en esta PC') : !active ? (mode===0?'Prepará la estación':'Conectate a la principal')
    : mode===0 ? 'Distribuí las ventanas' : room?.mine ? 'Vista reservada' : room ? 'Elegí una ventana' : 'Buscando la estación';
  $: subtitle = mode===2 ? (isolated?'La demo empieza en la separación. Cerrá la ventana para terminar.':'Abrí los tres paneles sin configurar una red.') : !active
    ? mode===0 ? 'Esta PC recibe la telemetría y controla la misión.' : 'La computadora principal decide cuándo comienza la sesión.'
    : mode===0 ? 'Esperá a los otros equipos o seleccioná las vistas que querés abrir acá.'
    : room?.mine ? 'La ventana se abrirá cuando la principal inicie la estación.' : 'Seleccioná una vista disponible cuando aparezca la principal.';

  const host = (action:string, view='') => invoke<Room>('host_room',{action,view});
  const probe = (view:string) => invoke<Room>('probe_room',{ip:ip.trim(),id,view});
  function stopPolling(){ ++revision; clearTimeout(timer); }
  onDestroy(stopPolling);

  async function launch(kind:string, view=''){
    busy=true;
    try {await invoke('enter_station',{mode:kind,view,ip:room?.ip ?? ''}); stopPolling();}
    catch(e){ error=String(e); busy=false; }
  }

  async function poll(){
    const run = ++revision;
    clearTimeout(timer);
    try {
      const refresh = Date.now()-lastRefresh > 5000;
      const data = mode===0 ? await host(refresh?'addresses':'status') : await probe(wanted);
      if(run!==revision) return;
      if(data.ips){addresses=data.ips.join(' · '); lastRefresh=Date.now();}
      room=data;
      searching=false;
      if(mode===1){
        ip=data.ip;
        if(data.mine && data.started && data.mine===wanted) {await launch('client',wanted); return;}
        if(wanted && data.mine!==wanted){wanted='';error='Vista ocupada. Elegí otra ventana.';}
        if(data.started && !data.mine) error='Esta sesión ya comenzó.';
      }
    } catch(e){
      if(run!==revision) return;
      room=null;
      searching=true;
      if(mode===0 || String(e).includes('IP')) error=String(e);
    }
    if(run===revision) timer=setTimeout(poll,700);
  }

  async function begin(){
    if(mode===2){await launch(isolated?'benchmark':'local');return;}
    busy=true;
    error='';
    try {
      if(wifi){
        const alphabet='ABCDEFGHJKLMNPQRSTUVWXYZ23456789';
        const token=mode===0 ? Array.from(crypto.getRandomValues(new Uint8Array(14)),n=>alphabet[n%32]).join('') : clean;
        await invoke('setup_wifi',{host:mode===0,ssid:'ACRUX-'+token.slice(0,4),key:token.slice(4)});
        code=token.slice(0,4)+'-'+token.slice(4);
      }
      if(mode===0){
        room=await host('create');
        addresses=room.ips?.join(' · ') ?? '';
      }
      active=true;
      void poll();
    } catch(e){
      if(mode===0) await host('cancel').catch(()=>{});
      error=wifi ? 'No se pudo conectar por Wi-Fi. Podés usar una red existente. '+String(e) : String(e);
    } finally {busy=false;}
  }

  async function choose(view:string){
    error='';
    if(mode===1){wanted=wanted===view?'':view;void poll();return;}
    stopPolling();
    try{room=await host('toggle',view);}
    catch(e){error=String(e);}
    void poll();
  }

  async function back(){
    busy=true;stopPolling();
    if(mode===0) await host('cancel').catch(()=>{});
    else if(ip) await probe('').catch(()=>{});
    active=false; searching=false; room=null; wanted=''; ip=''; code=''; error=''; busy=false;
  }

  function label(view:typeof panels[number][0],description:string, current:Room|null,role:number,live:boolean){
    if(role===2) return description;
    if(view==='container') return role===0?'Esta PC · Principal':current?.host ?? 'Principal';
    if(!live) return description;
    const slot=current?.[view];
    if(role===1 && current?.mine===view || role===0 && slot?.local) return 'Esta PC';
    return slot?.name ?? (role===0?'Asignar a esta PC':current?'Disponible':'Esperando conexión');
  }
</script>

<main>
  <section>
    <header><img src={logo} alt="" /><b>ACRUX</b><span>Estación terrena</span>
      {#if active}<button class="back" disabled={busy} on:click={back}>← Volver</button>{/if}
    </header>
    {#if !active}
      <nav>
        {#each modes as name,i}
          <button class:selected={mode===i} aria-pressed={mode===i} disabled={busy} on:click={()=>{mode=i;error='';ip='';code='';}}>{name}</button>
        {/each}
      </nav>
    {/if}
    <h1>{title}</h1>
    <p>{subtitle}</p>
    {#if active}
      <div class="info">
        {#if mode===0}
          {#if wifi}<span>Clave de sala <b class="code">{code}</b></span>{:else}<strong>Red local</strong>{/if}
          <small>{addresses}</small>
        {:else}
          <strong>{room?.host ?? 'Buscando por LAN…'}</strong>
          {#if searching}<input aria-label="IP de la principal" placeholder="IP de la principal" bind:value={ip} on:change={()=>{wanted='';void poll();}} />{:else}<small>{ip}</small>{/if}
        {/if}
      </div>
    {/if}
    <div class="views">
      {#each panels as [view,name,description]}
        {@const slot = view==='container'?null:room?.[view]}
        {@const mine = (mode===2 && (!isolated || view==='pocketqube')) || (mode===0 ? view==='container'||slot?.local : room?.mine===view)}
        <button class="preview" class:mine disabled={!active || busy || !room || view==='container' || !!slot && !mine || room.started}
          on:click={()=>choose(view)} aria-pressed={!!mine}>
          <img src={'/previews/'+view+'.jpg'} alt={'Vista previa de '+name} />
          <div><strong>{name}</strong>{#if mine}<b aria-hidden="true">✓</b>{/if}</div>
          <small>{label(view,description,room,mode,active)}</small>
        </button>
      {/each}
    </div>
    <footer>
      {#if !active}
        {#if mode===2}
          <select bind:value={isolated} aria-label="Prueba local">
            <option value={false}>Tres ventanas</option>
            <option value={true}>Solo PocketQube · Demo</option>
          </select>
        {:else}
          <div class="network">
            <select bind:value={wifi} disabled={busy} aria-label="Tipo de red">
              <option value={true}>{mode===0?'Crear Wi-Fi local':'Wi-Fi de ACRUX'}</option>
              <option value={false}>Red existente</option>
            </select>
            {#if mode===1 && wifi}
              <input aria-label="Clave de sala" placeholder="Clave de sala" bind:value={code} maxlength="18" />
            {:else if mode===1}
              <input aria-label="IP opcional" placeholder="IP opcional" bind:value={ip} />
            {/if}
          </div>
        {/if}
        <button class="primary" disabled={busy || mode===1 && wifi && clean.length!==14} on:click={begin}>
          {busy?'Preparando…':mode===0?'Crear sala':mode===1?'Conectar':isolated?'Iniciar prueba':'Abrir ventanas'} →
        </button>
      {:else if mode===0}
        <span>{1+Number(!!room?.pocketqube)+Number(!!room?.flight)} de 3 vistas asignadas</span>
        <button class="primary" disabled={!ready || busy} on:click={()=>launch('host')}>Iniciar estación →</button>
      {:else}
        <span>{room?.mine?'Esperando el inicio desde la principal…':room?'Elegí tu vista para confirmar':'Verificá que ambas PC estén en la misma red.'}</span>
      {/if}
    </footer>
    {#if error}<p role="alert">{error}</p>
      {#if mode===1 && wifi && clean.length===14 && !active}
        <p class="hint">También podés conectar Windows a ACRUX-{clean.slice(0,4)} con la clave {clean.slice(4)} y elegir Red existente.</p>
      {/if}
    {:else if !active && wifi && mode===1}<p class="hint">Usá la clave de la principal. Windows cambiará la conexión Wi-Fi de esta PC.</p>
    {:else if !active && mode===0}<p class="hint">Usá una red privada de confianza. No necesitás internet.</p>{/if}
  </section>
</main>

<style>
  main{position:fixed;inset:0;overflow:auto;background:#f4f7fb;color:#122c49;font:16px 'Segoe UI',sans-serif;display:flex;padding:24px 5vw}
  section{width:min(100%,1000px);margin:auto}
  header,nav,footer,.info,.network,.preview div{display:flex;align-items:center;gap:12px}
  header{margin-bottom:30px}header img{height:42px;width:42px;object-fit:contain}header b{font-size:22px;letter-spacing:1px}header span{border-left:1px solid #bbc9d7;padding-left:14px;color:#526881}
  button,input,select{font:inherit;color:inherit;border:1px solid #b8c7d8;background:white;border-radius:10px;padding:11px 16px}
  button,select{cursor:pointer}button{font-weight:600}button:disabled{cursor:default}button:focus-visible{outline:3px solid #4996df;outline-offset:3px}
  .back,.primary{margin-left:auto}nav{padding:5px;background:#e3eaf3;border-radius:12px;gap:4px;width:fit-content}nav button{background:none;border:none;padding:9px 22px;color:#445a72}nav .selected{background:white;color:#123a67;box-shadow:0 1px 4px #1d426028}
  h1{font-size:clamp(26px,3.2vw,36px);letter-spacing:-1px;margin:24px 0 6px}p,small,footer{color:#455e76;line-height:1.45}small{font-size:15px}
  .info{padding:14px 18px;background:#e3edf9;border-radius:10px;justify-content:space-between;margin-top:20px;flex-wrap:wrap}.code{font:700 20px Consolas,monospace;margin-left:10px;user-select:text}
  .views{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:16px;margin:26px 0}
  .preview{text-align:left;overflow:hidden;border:2px solid #d6e0eb;padding:10px 10px 15px;border-radius:14px;box-shadow:0 3px 8px #17345806}
  .preview img{width:100%;display:block;aspect-ratio:5/3;border-radius:6px}
  .preview div{margin:12px 6px 2px;font-size:18px;justify-content:space-between}.preview small{display:block;margin:0 6px;font-weight:400;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
  .mine,.preview:enabled:hover{border-color:#1868bd}.mine b{background:#1868bd;color:white;width:22px;height:22px;text-align:center;border-radius:50%;font-size:15px}.mine small{color:#125897;font-weight:600}
  input{width:188px}.primary{background:#154f90;color:white;border:0;padding:13px 24px}.primary:enabled:hover{background:#103a69}.primary:disabled{background:#647a90}
  .hint,[role=alert]{font-size:14px;margin-top:12px}[role=alert]{color:#982a1f;overflow-wrap:anywhere}
  @media(max-height:620px){header{margin-bottom:12px}h1{margin-top:12px}.views{margin:14px 0}main{padding:14px 4vw}}
</style>
