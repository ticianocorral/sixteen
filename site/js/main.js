// SixteeN — manual: interações mínimas.

// Ano do rodapé.
document.getElementById("ano").textContent = new Date().getFullYear();

// Revelação sutil ao rolar (figuras, cartões e cabeçalhos de seção).
const alvos = document.querySelectorAll(
  ".figura, .passo, .lateral, .aviso, .sumario-lista, .tabela"
);
alvos.forEach((el) => el.classList.add("reveal-in"));
const io = new IntersectionObserver(
  (entradas) => {
    for (const e of entradas) {
      if (e.isIntersecting) {
        e.target.classList.add("reveal-ok");
        io.unobserve(e.target);
      }
    }
  },
  { threshold: 0.15 }
);
alvos.forEach((el) => io.observe(el));

// Idioma: o <head> já escolheu antes do paint; aqui ficam o botão EN/PT e
// os textos alternativos das imagens.
function aplicarIdioma(l) {
  const raiz = document.documentElement;
  raiz.dataset.lang = l;
  raiz.lang = l === "pt" ? "pt-BR" : "en";
  document.title = l === "pt" ? "SixteeN — manual do proprietário" : "SixteeN — owner's manual";
  document.querySelectorAll("img[data-alt-en]").forEach((img) => {
    img.alt = img.dataset[l === "pt" ? "altPt" : "altEn"];
  });
  document.querySelectorAll("[data-seletor-para]").forEach(atualizarAltSeletor);
  const banner = document.getElementById("konami");
  if (banner && banner.classList.contains("konami-ok")) banner.textContent = konamiOk();
}
document.querySelectorAll("[data-set-lang]").forEach((b) => {
  b.addEventListener("click", () => {
    const l = b.dataset.setLang;
    try { localStorage.setItem("sixteen-lang", l); } catch (e) {}
    aplicarIdioma(l);
  });
});

// Seletores: um grupo de botões troca a imagem da figura irmã.
function atualizarAltSeletor(grupo) {
  const fig = document.querySelector(`[data-seletor="${grupo.dataset.seletorPara}"]`);
  const ativo = grupo.querySelector('[aria-pressed="true"]');
  if (!fig || !ativo) return;
  const titulo = grupo.dataset.seletorPara === "tv" ? "Contra III" : "SixteeN";
  const l = document.documentElement.dataset.lang;
  const rotulo = ativo.querySelector(`[data-l="${l}"]`) || ativo;
  fig.querySelector("[data-seletor-img]").alt = `${titulo} — ${rotulo.textContent.trim()}`;
}
document.querySelectorAll("[data-seletor-para]").forEach((grupo) => {
  const fig = document.querySelector(`[data-seletor="${grupo.dataset.seletorPara}"]`);
  if (!fig) return;
  const img = fig.querySelector("[data-seletor-img]");
  const botoes = grupo.querySelectorAll("button[data-src]");
  // Todas as variações carregam quando o seletor chega perto da tela, e a
  // troca só acontece com a imagem nova já decodificada. Trocar o `src` de
  // um <img loading="lazy"> não recarrega no Safari — por isso nada de
  // lazy aqui, e o cache em `prontas` garante a troca na hora.
  const prontas = new Map();
  const carregar = (src) => {
    if (!prontas.has(src)) {
      const i = new Image();
      i.decoding = "async";
      i.src = src;
      prontas.set(src, i.decode ? i.decode().catch(() => {}) : Promise.resolve());
    }
    return prontas.get(src);
  };
  new IntersectionObserver((entradas, obs) => {
    if (entradas.some((e) => e.isIntersecting)) {
      botoes.forEach((b) => carregar(b.dataset.src));
      obs.disconnect();
    }
  }, { rootMargin: "600px 0px" }).observe(grupo);
  let pedido = 0;
  botoes.forEach((b) => {
    b.addEventListener("click", () => {
      botoes.forEach((o) => o.setAttribute("aria-pressed", String(o === b)));
      atualizarAltSeletor(grupo);
      const meu = ++pedido;
      carregar(b.dataset.src).then(() => {
        if (meu === pedido) img.src = b.dataset.src; // cliques rápidos: vale o último
      });
    });
  });
});

aplicarIdioma(document.documentElement.dataset.lang === "pt" ? "pt" : "en");

// Versão real da release mais nova (pré-releases incluídas: a 2.0 é beta).
// O texto fixo no HTML é o piso — a API só troca por uma versão MAIS NOVA,
// nunca volta para uma release estável mais antiga.
const selos = document.querySelectorAll("[data-release]");
function versao(v) {
  const [nucleo, pre] = String(v).replace(/^v/, "").split("-");
  return { n: nucleo.split(".").map((x) => parseInt(x, 10) || 0), final: !pre };
}
function maisNova(a, b) {
  const va = versao(a), vb = versao(b);
  for (let i = 0; i < 3; i++) {
    if ((va.n[i] || 0) !== (vb.n[i] || 0)) return (va.n[i] || 0) > (vb.n[i] || 0);
  }
  return va.final && !vb.final;
}
if (selos.length) {
  const atual = selos[0].textContent.trim();
  fetch("https://api.github.com/repos/ticianocorral/sixteen/releases?per_page=10")
    .then((r) => (r.ok ? r.json() : Promise.reject(r.status)))
    .then((lista) => {
      let melhor = atual;
      lista
        .filter((r) => !r.draft && r.tag_name)
        .forEach((r) => {
          if (maisNova(r.tag_name, melhor)) melhor = r.tag_name.replace(/^v/, "");
        });
      if (melhor !== atual) selos.forEach((s) => (s.textContent = melhor));
    })
    .catch(() => {}); // sem rede ou rate limit: fica o valor do HTML
}

// Código Konami no site também — claro que sim. O bannerzinho fica lá
// embaixo convidando; quem completa vê a mensagem virar.
const konami = [
  "ArrowUp", "ArrowUp", "ArrowDown", "ArrowDown",
  "ArrowLeft", "ArrowRight", "ArrowLeft", "ArrowRight", "b", "a",
];
let passo = 0;
document.addEventListener("keydown", (ev) => {
  const ok = ev.key === konami[passo] || ev.key.toLowerCase() === konami[passo];
  passo = ok ? passo + 1 : ev.key === konami[0] ? 1 : 0;
  if (passo === konami.length) {
    passo = 0;
    const banner = document.getElementById("konami");
    if (banner) {
      banner.classList.add("konami-ok");
      banner.textContent = konamiOk();
    }
  }
});

function konamiOk() {
  return document.documentElement.dataset.lang === "pt"
    ? "código Konami aceito — no app, isso libera o modo dev ↑↑↓↓←→←→BA"
    : "Konami code accepted — in the app, this unlocks dev mode ↑↑↓↓←→←→BA";
}
