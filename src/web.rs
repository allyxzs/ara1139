//! Trilingual page for ARA 1139 (EN default, PT, ES): dawn horizon, break timeline.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1139 — Vision Plan</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:#fdf4ff;background:radial-gradient(1000px 520px at 50% -18%,rgba(244,114,182,.5),transparent 65%),radial-gradient(900px 560px at 108% 112%,rgba(56,189,248,.42),transparent 60%),linear-gradient(180deg,#1b1035 0%,#101736 55%,#0a1a33 100%);min-height:100vh}
.wrap{max-width:1160px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.18);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#fbcfe8;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#f472b6,#38bdf8);color:#1b1035}
h1{font-size:clamp(32px,5vw,56px);margin:20px 0 4px;background:linear-gradient(90deg,#f9a8d4,#c4b5fd,#7dd3fc);-webkit-background-clip:text;background-clip:text;color:transparent}
.sub{color:#ddd6fe;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.15);border-radius:28px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;box-shadow:0 18px 50px rgba(0,0,0,.35)}
.horizon{position:relative;height:190px;border-radius:24px;overflow:hidden;background:linear-gradient(180deg,#312e81 0%,#7e57c2 34%,#f472b6 62%,#fda4af 78%,#38bdf8 130%)}
.sun{position:absolute;left:50%;bottom:-72px;width:190px;height:190px;margin-left:-95px;border-radius:50%;background:radial-gradient(circle,#fff7ed,#fda4af 55%,rgba(244,114,182,0) 72%)}
.hline{position:absolute;left:4%;right:4%;bottom:52px;height:4px;border-radius:99px;background:rgba(255,255,255,.85);box-shadow:0 0 18px rgba(255,255,255,.8)}
.dot{position:absolute;bottom:44px;width:20px;height:20px;margin-left:-10px;border-radius:50%;background:#fff;border:4px solid #f472b6;box-shadow:0 0 16px #f9a8d4}
.dot span{position:absolute;top:24px;left:50%;transform:translateX(-50%);font-size:11px;font-weight:700;color:#fff;text-shadow:0 1px 6px #312e81;white-space:nowrap}
.hlabel{position:absolute;top:14px;left:18px;font-weight:800;letter-spacing:.08em;text-transform:uppercase;font-size:13px;color:#fff;text-shadow:0 1px 8px #312e81}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:14px;margin-top:16px}
.stat{border-radius:22px;padding:16px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14)}
.stat small{color:#f9a8d4;font-weight:700;text-transform:uppercase;letter-spacing:.06em}
.stat b{display:block;font-size:40px;margin-top:4px}
.wrow{display:grid;grid-template-columns:minmax(64px,90px) 1fr minmax(120px,auto);gap:12px;align-items:center;padding:10px 0;border-bottom:1px solid rgba(255,255,255,.09)}
.wbar{height:20px;border-radius:99px;background:rgba(255,255,255,.13);overflow:hidden}
.wbar i{display:block;height:100%;border-radius:99px;background:linear-gradient(90deg,#f472b6,#a78bfa,#38bdf8)}
.timeline{display:flex;flex-wrap:wrap;gap:9px;margin-top:12px}
.slot{border-radius:999px;padding:9px 15px;font-weight:800;background:linear-gradient(90deg,rgba(244,114,182,.35),rgba(56,189,248,.35));border:1px solid rgba(255,255,255,.35)}
.slot small{display:block;font-weight:600;color:#e0e7ff;font-size:11px}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:14px}
label{font-size:13px;font-weight:700;color:#fbcfe8;display:block}
input{width:100%;margin-top:6px;border-radius:14px;border:1px solid rgba(255,255,255,.25);background:rgba(10,16,40,.75);color:#fff;padding:12px;font-size:16px}
.btn{border:0;border-radius:999px;padding:13px 26px;font-weight:800;font-size:16px;background:linear-gradient(90deg,#f472b6,#38bdf8);color:#1b1035;cursor:pointer;margin-top:16px}
.note{color:#c7d2fe;font-size:14px;line-height:1.6;margin-top:16px}
.warn{color:#fde68a;font-weight:700}
.goal{font-size:20px;font-weight:800}
@media(max-width:560px){.wrow{grid-template-columns:56px 1fr}.wrow .wmeta{grid-column:2}.dot span{display:none}.dot:nth-child(3n) span{display:block}}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1139</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card">
<div class="horizon"><div class="sun"></div><div class="hlabel" data-i18n="horizon"></div><div class="hline"></div><div id="dots"></div></div>
<p class="goal" id="goal"></p>
<div class="stats">
<div class="stat"><small data-i18n="final_interval"></small><b id="s-interval">–</b></div>
<div class="stat"><small data-i18n="breaks_day"></small><b id="s-breaks">–</b></div>
<div class="stat"><small data-i18n="break_min_day"></small><b id="s-min">–</b></div>
<div class="stat"><small data-i18n="total_breaks"></small><b id="s-total">–</b></div>
<div class="stat"><small data-i18n="total_minutes"></small><b id="s-totalmin">–</b></div>
</div>
<p class="note"><strong data-i18n="rule"></strong> <span data-i18n="rule_text"></span></p>
<p class="note" data-i18n="days_note"></p>
<div id="warnings"></div>
</section>
<section class="card"><h2 data-i18n="progression"></h2><div id="weeks"></div></section>
<section class="card"><h2 data-i18n="schedule"></h2><div class="timeline" id="slots"></div></section>
<section class="card"><h2 data-i18n="build"></h2>
<div class="grid">
<label><span data-i18n="goal"></span><input id="f-goal" type="text" maxlength="120"></label>
<label><span data-i18n="weeks"></span><input id="f-weeks" type="number" min="1" max="12"></label>
<label><span data-i18n="work_day"></span><input id="f-work" type="number" min="30" max="960"></label>
<label><span data-i18n="start_every"></span><input id="f-start" type="number" min="10" max="90"></label>
<label><span data-i18n="target_every"></span><input id="f-target" type="number" min="10" max="90"></label>
<label><span data-i18n="break_sec"></span><input id="f-sec" type="number" min="10" max="300"></label>
<label><span data-i18n="start_time"></span><input id="f-time" type="time"></label>
</div>
<button class="btn" id="run" data-i18n="build"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Vision Plan",subtitle:"A gradual horizon for visual comfort: week by week the pause interval shortens toward your target, with a daily 20-20-20 break schedule — private and offline.",horizon:"Break horizon · final week",progression:"Weekly progression",schedule:"Daily break schedule (final week)",week:"Week",every:"every",min:"min",breaks_day:"Breaks / day",break_min_day:"Break minutes / day",focus:"focus",build:"Build my plan",goal:"Goal",weeks:"Weeks (1–12)",work_day:"Work minutes / day",start_every:"Start: break every (min)",target_every:"Target: break every (min)",break_sec:"Break length (seconds)",start_time:"Day starts at",total_breaks:"Breaks in the whole plan",total_minutes:"Break minutes in the plan",final_interval:"Final interval (min)",rule:"The 20-20-20 pause:",rule_text:"every 20 minutes, look at something about 20 feet (6 m) away for 20 seconds. Here the interval and length are yours — the plan just walks you there gradually.",days_note:"Totals assume 5 workdays per week. Breaks fall inside the work block, never at its exact end.",limits:"Honest limits: comfort breaks and habits only — this does not treat any eye condition and does not replace an ophthalmologist, a prescription or glasses. Sudden vision loss, pain or flashes are an emergency: seek urgent care.",ok:"Plan updated.",err:"Check the values: weeks 1–12, interval 10–90 min with target ≤ start, break 10–300 s, day must end by 24:00.",look_far:"look far away (20 ft / 6 m)",blink:"blink slowly and fully",light:"check light and glare",distance:"check screen distance",posture:"relax shoulders, sit back",warn_interval_long:"Target interval is still long (> 30 min): consider shortening it over more weeks.",warn_long_day:"Very long screen day (> 10 h): longer pauses away from the screen matter too.",warn_short_break:"Breaks under 20 s are shorter than the classic 20-20-20 pause.",warnings:"Worth noticing",none:"Nothing to flag.",at:"at",seconds:"s"},
pt:{title:"Plano de Visão",subtitle:"Um horizonte gradual para o conforto visual: semana a semana o intervalo entre pausas encurta até a sua meta, com agenda diária de pausas 20-20-20 — privado e offline.",horizon:"Horizonte de pausas · semana final",progression:"Progressão semanal",schedule:"Agenda diária de pausas (semana final)",week:"Semana",every:"a cada",min:"min",breaks_day:"Pausas / dia",break_min_day:"Minutos de pausa / dia",focus:"foco",build:"Montar meu plano",goal:"Meta",weeks:"Semanas (1–12)",work_day:"Minutos de trabalho / dia",start_every:"Início: pausa a cada (min)",target_every:"Meta: pausa a cada (min)",break_sec:"Duração da pausa (segundos)",start_time:"O dia começa às",total_breaks:"Pausas no plano inteiro",total_minutes:"Minutos de pausa no plano",final_interval:"Intervalo final (min)",rule:"A pausa 20-20-20:",rule_text:"a cada 20 minutos, olhe para algo a cerca de 6 m (20 pés) por 20 segundos. Aqui o intervalo e a duração são seus — o plano só te leva até lá aos poucos.",days_note:"Os totais assumem 5 dias úteis por semana. As pausas caem dentro do bloco de trabalho, nunca exatamente no fim dele.",limits:"Limites honestos: só pausas de conforto e hábitos — isto não trata nenhuma doença dos olhos e não substitui oftalmologista, prescrição ou óculos. Perda súbita de visão, dor ou flashes são urgência: procure atendimento imediato.",ok:"Plano atualizado.",err:"Confira os valores: semanas 1–12, intervalo 10–90 min com meta ≤ início, pausa 10–300 s, o dia precisa terminar até 24:00.",look_far:"olhe para longe (6 m)",blink:"pisque devagar e por completo",light:"confira luz e reflexo",distance:"confira a distância da tela",posture:"relaxe os ombros, recoste-se",warn_interval_long:"O intervalo-alvo ainda é longo (> 30 min): considere encurtá-lo em mais semanas.",warn_long_day:"Dia de tela muito longo (> 10 h): pausas maiores longe da tela também importam.",warn_short_break:"Pausas abaixo de 20 s são mais curtas que a clássica pausa 20-20-20.",warnings:"Vale notar",none:"Nada a sinalizar.",at:"às",seconds:"s"},
es:{title:"Plan de Visión",subtitle:"Un horizonte gradual para el confort visual: semana a semana el intervalo entre pausas se acorta hasta tu meta, con agenda diaria de pausas 20-20-20 — privado y sin conexión.",horizon:"Horizonte de pausas · semana final",progression:"Progresión semanal",schedule:"Agenda diaria de pausas (semana final)",week:"Semana",every:"cada",min:"min",breaks_day:"Pausas / día",break_min_day:"Minutos de pausa / día",focus:"enfoque",build:"Crear mi plan",goal:"Meta",weeks:"Semanas (1–12)",work_day:"Minutos de trabajo / día",start_every:"Inicio: pausa cada (min)",target_every:"Meta: pausa cada (min)",break_sec:"Duración de la pausa (segundos)",start_time:"El día empieza a las",total_breaks:"Pausas en todo el plan",total_minutes:"Minutos de pausa en el plan",final_interval:"Intervalo final (min)",rule:"La pausa 20-20-20:",rule_text:"cada 20 minutos, mira algo a unos 6 m (20 pies) durante 20 segundos. Aquí el intervalo y la duración son tuyos: el plan solo te lleva hasta allí poco a poco.",days_note:"Los totales suponen 5 días laborables por semana. Las pausas caen dentro del bloque de trabajo, nunca justo al final.",limits:"Límites honestos: solo pausas de confort y hábitos — esto no trata ninguna enfermedad ocular y no sustituye a un oftalmólogo, una receta ni las gafas. La pérdida súbita de visión, el dolor o los destellos son una urgencia: busca atención inmediata.",ok:"Plan actualizado.",err:"Revisa los valores: semanas 1–12, intervalo 10–90 min con meta ≤ inicio, pausa 10–300 s, el día debe terminar antes de las 24:00.",look_far:"mira a lo lejos (6 m)",blink:"parpadea despacio y por completo",light:"revisa luz y reflejos",distance:"revisa la distancia de la pantalla",posture:"relaja los hombros, recuéstate",warn_interval_long:"El intervalo meta sigue siendo largo (> 30 min): considera acortarlo en más semanas.",warn_long_day:"Día de pantalla muy largo (> 10 h): las pausas más largas lejos de la pantalla también importan.",warn_short_break:"Las pausas de menos de 20 s son más cortas que la clásica pausa 20-20-20.",warnings:"Vale la pena notar",none:"Nada que señalar.",at:"a las",seconds:"s"}};
let lang=localStorage.getItem("ara1139-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang],d=data;
 document.getElementById("goal").textContent=d.goal+" · "+d.startTime+" → "+d.endTime;
 document.getElementById("s-interval").textContent=d.finalBreakEveryMin;
 document.getElementById("s-breaks").textContent=d.breaksPerDay;
 document.getElementById("s-min").textContent=d.breakMinutesPerDay;
 document.getElementById("s-total").textContent=d.totalBreaksPlan;
 document.getElementById("s-totalmin").textContent=d.totalBreakMinutesPlan;
 const maxE=Math.max.apply(null,d.weeks.map(w=>w.breakEveryMin));
 document.getElementById("weeks").innerHTML=d.weeks.map(w=>
  '<div class="wrow"><strong>'+t.week+" "+w.week+'</strong><div class="wbar"><i style="width:'+(w.breakEveryMin/maxE*100)+'%"></i></div><span class="wmeta">'+t.every+" "+w.breakEveryMin+" "+t.min+" · "+w.breaksPerDay+"/"+t.breaks_day.split("/")[1].trim()+" · "+t.focus+": "+t[w.focus]+"</span></div>").join("");
 document.getElementById("slots").innerHTML=d.schedule.map(b=>
  '<div class="slot">'+b.time+'<small>'+b.seconds+t.seconds+" · "+t[b.instruction]+"</small></div>").join("");
 const startMin=+d.startTime.slice(0,2)*60+ +d.startTime.slice(3);
 document.getElementById("dots").innerHTML=d.schedule.map(b=>{
  const m=+b.time.slice(0,2)*60+ +b.time.slice(3);
  const pct=4+(m-startMin)/d.workMinutesPerDay*92;
  return '<div class="dot" style="left:'+pct+'%"><span>'+b.time+"</span></div>";}).join("");
 document.getElementById("warnings").innerHTML='<p class="note"><strong>'+t.warnings+":</strong> "+
  (d.warnings.length?d.warnings.map(w=>'<span class="warn">'+t["warn_"+w]+"</span>").join(" "):t.none)+"</p>";}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1139-lang",lang);apply();});
function fill(d){document.getElementById("f-goal").value=d.goal;
 document.getElementById("f-weeks").value=d.weeks.length;
 document.getElementById("f-work").value=d.workMinutesPerDay;
 document.getElementById("f-start").value=d.weeks[0].breakEveryMin;
 document.getElementById("f-target").value=d.finalBreakEveryMin;
 document.getElementById("f-sec").value=d.breakSeconds;
 document.getElementById("f-time").value=d.startTime;}
document.getElementById("run").onclick=async()=>{try{
 const body={goal:document.getElementById("f-goal").value,
  weeks:+document.getElementById("f-weeks").value,
  workMinutesPerDay:+document.getElementById("f-work").value,
  startBreakEveryMin:+document.getElementById("f-start").value,
  targetBreakEveryMin:+document.getElementById("f-target").value,
  breakSeconds:+document.getElementById("f-sec").value,
  startTime:document.getElementById("f-time").value};
 const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
 if(!r.ok)throw 0; data=await r.json(); render();
 document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;fill(d);apply();});
apply();
</script></body></html>
"##;
