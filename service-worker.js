// Retire Sandspiel's old offline cache worker without touching local drafts.
self.addEventListener("install", () => self.skipWaiting());
self.addEventListener("activate", event => {
  event.waitUntil(self.clients.claim().then(() => self.registration.unregister()));
});
