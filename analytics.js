(function() {
  'use strict';

  var scriptTag = document.currentScript;
  var ENDPOINT = (scriptTag && scriptTag.getAttribute('data-endpoint')) || '/api/analytics';
  var CONSENT_MODE = (scriptTag && scriptTag.getAttribute('data-consent-mode')) || 'exempt';
  var CONSENT_KEY = 'zzz_consent';
  var SESSION_KEY = 'zzz_session_id';
  var SITE_ID = window.location.hostname;

  // Custom banner text
  var BANNER_TEXT = (scriptTag && scriptTag.getAttribute('data-banner-text'))
    || 'We use privacy-first analytics to improve this site. No cookies are used.';
  var ACCEPT_TEXT = (scriptTag && scriptTag.getAttribute('data-accept-text')) || 'Accept';
  var DENY_TEXT = (scriptTag && scriptTag.getAttribute('data-deny-text')) || 'Deny';

  // --- Consent Management ---

  function getConsent() {
    try { return localStorage.getItem(CONSENT_KEY); } catch(e) { return null; }
  }

  function setConsent(val) {
    try { localStorage.setItem(CONSENT_KEY, val); } catch(e) {}
  }

  function removeConsent() {
    try { localStorage.removeItem(CONSENT_KEY); } catch(e) {}
  }

  // Public API: revoke consent
  window.zzzRevokeConsent = function() {
    removeConsent();
    removeBanner();
    if (CONSENT_MODE !== 'exempt') showBanner();
  };

  // Public API: check consent status
  window.zzzGetConsent = function() {
    return getConsent() || (CONSENT_MODE === 'exempt' ? 'exempt' : 'pending');
  };

  function shouldTrack() {
    if (CONSENT_MODE === 'exempt') return true;
    var consent = getConsent();
    if (consent === 'granted') return true;
    if (consent === 'denied') return false;
    // absent
    if (CONSENT_MODE === 'notice') return true;
    return false; // strict: no tracking until granted
  }

  function shouldShowBanner() {
    if (CONSENT_MODE === 'exempt') return false;
    var consent = getConsent();
    if (consent === 'granted' || consent === 'denied') return false;
    return true;
  }

  // --- Banner UI ---

  var BANNER_ID = 'zzz-consent-banner';

  function showBanner() {
    if (document.getElementById(BANNER_ID)) return;

    // Inject styles
    var style = document.createElement('style');
    style.textContent = [
      '#' + BANNER_ID + '{position:fixed;bottom:0;left:0;right:0;z-index:999999;',
      'background:#1a1a2e;color:#e0e0e0;padding:14px 20px;font-family:-apple-system,system-ui,sans-serif;',
      'font-size:14px;display:flex;align-items:center;justify-content:space-between;flex-wrap:wrap;gap:10px;',
      'box-shadow:0 -2px 10px rgba(0,0,0,0.3)}',
      '#' + BANNER_ID + ' .zzz-text{flex:1;min-width:200px;line-height:1.4}',
      '#' + BANNER_ID + ' .zzz-actions{display:flex;gap:8px;flex-shrink:0}',
      '#' + BANNER_ID + ' button{padding:8px 18px;border:none;border-radius:4px;cursor:pointer;font-size:14px;font-weight:500}',
      '#' + BANNER_ID + ' .zzz-accept{background:#4f46e5;color:#fff}',
      '#' + BANNER_ID + ' .zzz-accept:hover{background:#4338ca}',
      '#' + BANNER_ID + ' .zzz-deny{background:transparent;color:#a0a0a0;border:1px solid #444}',
      '#' + BANNER_ID + ' .zzz-deny:hover{color:#fff;border-color:#888}',
      '#' + BANNER_ID + ' .zzz-ccpa{color:#888;font-size:12px;text-decoration:underline;cursor:pointer;margin-top:2px}'
    ].join('');
    document.head.appendChild(style);

    // Build banner
    var banner = document.createElement('div');
    banner.id = BANNER_ID;
    banner.setAttribute('role', 'dialog');
    banner.setAttribute('aria-label', 'Cookie consent');

    var textDiv = document.createElement('div');
    textDiv.className = 'zzz-text';
    textDiv.textContent = BANNER_TEXT;

    var ccpa = document.createElement('div');
    ccpa.className = 'zzz-ccpa';
    ccpa.textContent = 'Do Not Sell My Personal Information';
    ccpa.onclick = onDeny;
    textDiv.appendChild(ccpa);

    var actionsDiv = document.createElement('div');
    actionsDiv.className = 'zzz-actions';

    var acceptBtn = document.createElement('button');
    acceptBtn.className = 'zzz-accept';
    acceptBtn.textContent = ACCEPT_TEXT;
    acceptBtn.onclick = onAccept;

    var denyBtn = document.createElement('button');
    denyBtn.className = 'zzz-deny';
    denyBtn.textContent = DENY_TEXT;
    denyBtn.onclick = onDeny;

    actionsDiv.appendChild(acceptBtn);
    actionsDiv.appendChild(denyBtn);
    banner.appendChild(textDiv);
    banner.appendChild(actionsDiv);
    document.body.appendChild(banner);
  }

  function removeBanner() {
    var el = document.getElementById(BANNER_ID);
    if (el) el.remove();
  }

  function onAccept() {
    setConsent('granted');
    removeBanner();
    if (!trackingStarted) initTracking();
  }

  function onDeny() {
    setConsent('denied');
    removeBanner();
  }

  // --- Tracking ---

  var trackingStarted = false;

  function getSessionId() {
    var id = sessionStorage.getItem(SESSION_KEY);
    if (!id) {
      id = crypto.randomUUID();
      sessionStorage.setItem(SESSION_KEY, id);
    }
    return id;
  }

  function sendEvent(endpoint, data) {
    var sessionId = getSessionId();
    var payload = JSON.stringify({
      session_id: sessionId,
      site_id: SITE_ID,
      page_path: window.location.pathname,
      timestamp: new Date().toISOString(),
      ...data
    });
    if (navigator.sendBeacon) {
      navigator.sendBeacon(ENDPOINT + '/' + endpoint, payload);
    } else {
      fetch(ENDPOINT + '/' + endpoint, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: payload,
        keepalive: true
      }).catch(function() {});
    }
  }

  function initTracking() {
    if (trackingStarted) return;
    trackingStarted = true;

    // 1. Page View
    sendEvent('pageview', {
      referrer: document.referrer || null,
      user_agent: navigator.userAgent
    });

    // 2. Scroll Depth Tracking
    var scrollDepths = [25, 50, 75, 100];
    var scrolledDepths = {};

    function trackScroll() {
      var scrollTop = window.scrollY || document.documentElement.scrollTop;
      var docHeight = document.documentElement.scrollHeight - window.innerHeight;
      var scrollPercent = docHeight > 0 ? Math.round((scrollTop / docHeight) * 100) : 100;
      for (var i = 0; i < scrollDepths.length; i++) {
        var depth = scrollDepths[i];
        if (scrollPercent >= depth && !scrolledDepths[depth]) {
          scrolledDepths[depth] = true;
          sendEvent('event', { event_type: 'scroll_depth', event_data: { depth: depth } });
        }
      }
    }

    var scrollTimeout;
    window.addEventListener('scroll', function() {
      clearTimeout(scrollTimeout);
      scrollTimeout = setTimeout(trackScroll, 100);
    }, { passive: true });

    // 3. Time on Page
    var startTime = Date.now();
    var timeIntervals = [10, 30, 60, 120, 300];
    var sentIntervals = {};

    function checkTimeOnPage() {
      var elapsed = Math.floor((Date.now() - startTime) / 1000);
      for (var i = 0; i < timeIntervals.length; i++) {
        var interval = timeIntervals[i];
        if (elapsed >= interval && !sentIntervals[interval]) {
          sentIntervals[interval] = true;
          sendEvent('event', { event_type: 'time_on_page', event_data: { seconds: interval } });
        }
      }
    }

    setInterval(checkTimeOnPage, 5000);

    window.addEventListener('beforeunload', function() {
      var totalTime = Math.floor((Date.now() - startTime) / 1000);
      sendEvent('event', { event_type: 'time_on_page', event_data: { seconds: totalTime, final: true } });
    });

    // 4. Link Click Tracking
    document.addEventListener('click', function(e) {
      var link = e.target.closest('a[href]');
      if (!link) return;
      var href = link.getAttribute('href');
      var isExternal = link.hostname !== window.location.hostname;
      sendEvent('event', {
        event_type: isExternal ? 'external_click' : 'link_click',
        event_data: { href: href, text: (link.textContent || '').trim().slice(0, 100) }
      });
    });
  }

  // --- Boot ---

  if (shouldShowBanner()) showBanner();
  if (shouldTrack()) initTracking();
})();
