const menu = document.querySelector('#menu');
const sidebar = document.querySelector('#sidebar');
menu?.addEventListener('click',()=>{
  const open = sidebar.classList.toggle('open');
  menu.setAttribute('aria-expanded',String(open));
});
sidebar?.querySelectorAll('a').forEach(a=>a.addEventListener('click',()=>{
  sidebar.classList.remove('open');menu?.setAttribute('aria-expanded','false');
}));
document.addEventListener('keydown',e=>{if(e.key==='Escape'){sidebar?.classList.remove('open');menu?.setAttribute('aria-expanded','false');}});
const search = document.querySelector('#search');
const entries = [...document.querySelectorAll('.entry')];
const apply = ()=>{
  const q = (search?.value || '').trim().toLocaleLowerCase();
  let n=0;
  entries.forEach(e=>{e.hidden=!e.dataset.search.toLocaleLowerCase().includes(q);if(!e.hidden)n++;});
  document.querySelectorAll('.category').forEach(h=>{
    let cur=h.nextElementSibling, shown=false;
    while(cur&&!cur.classList.contains('category')){if(cur.classList.contains('entry')&&!cur.hidden)shown=true;cur=cur.nextElementSibling;}
    h.hidden=!shown;
  });
  if(document.querySelector('#found'))document.querySelector('#found').textContent=`${n} / ${entries.length}項目`;
  if(document.querySelector('#no-results'))document.querySelector('#no-results').hidden=n!==0;
};
search?.addEventListener('input',apply);
document.querySelector('#reset')?.addEventListener('click',()=>{search.value='';apply();search.focus();});
