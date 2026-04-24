// Chain ID dyal owner — katji men l-URL parameter
const params = new URLSearchParams(window.location.search);
const CHAIN_ID = params.get("chain") || "LOCAL_CHAIN_ID_HERE";
const NODE_URL = params.get("node") || "http://localhost:8080";

const GRAPHQL_URL = `${NODE_URL}/chains/${CHAIN_ID}/applications/linetip`;

// ─── GraphQL helpers ──────────────────────────────────────────────

async function query(gql) {
  const res = await fetch(GRAPHQL_URL, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ query: gql }),
  });
  const json = await res.json();
  if (json.errors) throw new Error(json.errors[0].message);
  return json.data;
}

async function mutate(operation) {
  const res = await fetch(GRAPHQL_URL, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ query: `mutation { executeOperation(operation: ${operation}) }` }),
  });
  const json = await res.json();
  if (json.errors) throw new Error(json.errors[0].message);
  return json.data;
}

// ─── Load state from chain ────────────────────────────────────────

async function loadState() {
  try {
    const data = await query(`{
      totalReceived
      tipCount
      tips {
        from
        amount
        message
      }
    }`);

    document.getElementById("total-received").textContent =
      formatAmount(data.totalReceived) + " LIN";
    document.getElementById("tip-count").textContent = data.tipCount;
    renderTips(data.tips);
  } catch (err) {
    setStatus("Could not load state: " + err.message, "error");
  }
}

function renderTips(tips) {
  const list = document.getElementById("tips-list");
  if (!tips || tips.length === 0) {
    list.innerHTML = `<div class="empty">No tips yet — be the first!</div>`;
    return;
  }
  list.innerHTML = tips
    .map(
      (t) => `
      <div class="tip-item">
        <div class="tip-header">
          <span class="tip-from">${shortAddr(t.from)}</span>
          <span class="tip-amount">+${formatAmount(t.amount)} LIN</span>
        </div>
        ${t.message ? `<div class="tip-message">"${t.message}"</div>` : ""}
      </div>`
    )
    .join("");
}

// ─── Send tip ────────────────────────────────────────────────────

async function sendTip() {
  const amountRaw = parseFloat(document.getElementById("amount").value);
  const message = document.getElementById("message").value.trim();

  if (!amountRaw || amountRaw <= 0) {
    setStatus("Enter a valid amount.", "error");
    return;
  }

  // Linera Amount is in micro-tokens (1 LIN = 1_000_000 units)
  const amount = Math.round(amountRaw * 1_000_000);

  const btn = document.getElementById("tip-btn");
  btn.disabled = true;
  setStatus("Sending tip...");

  try {
    await mutate(`{ Tip: { amount: "${amount}", message: "${escapeStr(message)}" } }`);
    setStatus("Tip sent! Thank you ☕");
    document.getElementById("amount").value = "";
    document.getElementById("message").value = "";
    await loadState();
  } catch (err) {
    setStatus("Error: " + err.message, "error");
  } finally {
    btn.disabled = false;
  }
}

// ─── Utils ───────────────────────────────────────────────────────

function formatAmount(microTokens) {
  return (Number(microTokens) / 1_000_000).toFixed(2);
}

function shortAddr(addr) {
  if (!addr || addr.length < 12) return addr;
  return addr.slice(0, 6) + "..." + addr.slice(-4);
}

function escapeStr(s) {
  return s.replace(/\\/g, "\\\\").replace(/"/g, '\\"');
}

function setStatus(msg, type) {
  const el = document.getElementById("status");
  el.textContent = msg;
  el.style.color = type === "error" ? "#f87171" : "#7c6af7";
}

// ─── Init ────────────────────────────────────────────────────────

document.getElementById("owner-display").textContent =
  `Chain: ${shortAddr(CHAIN_ID)}`;

loadState();
// Poll l-state kull 3 secondat bash n-tips dial n-as katban real-time
setInterval(loadState, 3000);
