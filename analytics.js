(function() {
  'use strict';

  // Configurable endpoint: set via data-endpoint attribute on script tag
  // e.g. <script src="https://collector.example.com/analytics.js" data-endpoint="https://collector.example.com/api/analytics" async defer></script>
  const scriptTag = document.currentScript;
  const ANALYTICS_ENDPOINT = (scriptTag && scriptTag.getAttribute('data-endpoint')) || '/api/analytics';
  const SESSION_KEY = 'zzz_session_id';
  const SITE_ID = window.location.hostname;

  // Generate or retrieve session ID
  function getSessionId() {
    let sessionId = sessionStorage.getItem(SESSION_KEY);
    if (!sessionId) {
      sessionId = crypto.randomUUID();
      sessionStorage.setItem(SESSION_KEY, sessionId);
    }
    return sessionId;
  }

  const sessionId = getSessionId();
  const pagePath = window.location.pathname;

  // Beacon-based sending for reliability
  function sendEvent(endpoint, data) {
    const payload = JSON.stringify({
      session_id: sessionId,
      site_id: SITE_ID,
      page_path: pagePath,
      timestamp: new Date().toISOString(),
      ...data
    });

    if (navigator.sendBeacon) {
      navigator.sendBeacon(ANALYTICS_ENDPOINT + '/' + endpoint, payload);
    } else {
      fetch(ANALYTICS_ENDPOINT + '/' + endpoint, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: payload,
        keepalive: true
      }).catch(function() {});
    }
  }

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
        sendEvent('event', {
          event_type: 'scroll_depth',
          event_data: { depth: depth }
        });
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
  var timeIntervals = [10, 30, 60, 120, 300]; // seconds
  var sentIntervals = {};

  function checkTimeOnPage() {
    var elapsed = Math.floor((Date.now() - startTime) / 1000);
    for (var i = 0; i < timeIntervals.length; i++) {
      var interval = timeIntervals[i];
      if (elapsed >= interval && !sentIntervals[interval]) {
        sentIntervals[interval] = true;
        sendEvent('event', {
          event_type: 'time_on_page',
          event_data: { seconds: interval }
        });
      }
    }
  }

  setInterval(checkTimeOnPage, 5000);

  // Send final time on page unload
  window.addEventListener('beforeunload', function() {
    var totalTime = Math.floor((Date.now() - startTime) / 1000);
    sendEvent('event', {
      event_type: 'time_on_page',
      event_data: { seconds: totalTime, final: true }
    });
  });

  // 4. Link Click Tracking
  document.addEventListener('click', function(e) {
    var link = e.target.closest('a[href]');
    if (!link) return;

    var href = link.getAttribute('href');
    var isExternal = link.hostname !== window.location.hostname;

    sendEvent('event', {
      event_type: isExternal ? 'external_click' : 'link_click',
      event_data: {
        href: href,
        text: (link.textContent || '').trim().slice(0, 100)
      }
    });
  });
})();
