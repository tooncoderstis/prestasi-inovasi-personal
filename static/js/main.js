/* Prestasi & Inovasi M. Yais — interaksi ringan tanpa dependensi */
(function () {
  "use strict";

  /* 1. Dropdown navigasi: tutup saat klik di luar atau tekan Escape -------- */
  var drops = Array.prototype.slice.call(document.querySelectorAll(".nav-drop"));

  if (drops.length) {
    document.addEventListener("click", function (event) {
      drops.forEach(function (drop) {
        if (drop.open && !drop.contains(event.target)) {
          drop.open = false;
        }
      });
    });

    document.addEventListener("keydown", function (event) {
      if (event.key !== "Escape") return;
      var open = drops.filter(function (drop) {
        return drop.open;
      });
      if (!open.length) return;
      open.forEach(function (drop) {
        drop.open = false;
      });
      var summary = open[0].querySelector("summary");
      if (summary) summary.focus();
    });
  }

  /* 2. Lightbox galeri memakai <dialog> native ----------------------------- */
  var triggers = Array.prototype.slice.call(document.querySelectorAll("[data-lightbox]"));

  if (!triggers.length || typeof HTMLDialogElement === "undefined") {
    return;
  }

  var dialog = document.createElement("dialog");
  dialog.className = "lightbox";
  dialog.setAttribute("aria-label", "Galeri screenshot");
  dialog.innerHTML =
    '<div class="lightbox-inner">' +
    '<button type="button" class="lightbox-close" aria-label="Tutup galeri">&times;</button>' +
    "<figure>" +
    '<img alt="" src="" width="1600" height="900">' +
    "<figcaption></figcaption>" +
    "</figure>" +
    '<div class="lightbox-nav">' +
    '<button type="button" data-dir="-1" aria-label="Gambar sebelumnya">&#8592;</button>' +
    '<span class="lightbox-count" aria-live="polite"></span>' +
    '<button type="button" data-dir="1" aria-label="Gambar berikutnya">&#8594;</button>' +
    "</div>" +
    "</div>";
  document.body.appendChild(dialog);

  var image = dialog.querySelector("img");
  var caption = dialog.querySelector("figcaption");
  var counter = dialog.querySelector(".lightbox-count");
  var closeBtn = dialog.querySelector(".lightbox-close");
  var navButtons = Array.prototype.slice.call(dialog.querySelectorAll("[data-dir]"));
  var current = 0;

  function show(index) {
    var total = triggers.length;
    current = (index + total) % total;
    var trigger = triggers[current];
    var thumb = trigger.querySelector("img");
    image.src = trigger.getAttribute("href");
    image.alt = trigger.getAttribute("data-alt") || (thumb ? thumb.alt : "");
    caption.textContent = trigger.getAttribute("data-caption") || "";
    counter.textContent = current + 1 + " / " + total;
    navButtons.forEach(function (button) {
      button.hidden = total < 2;
    });
  }

  function openLightbox(index) {
    show(index);
    if (typeof dialog.showModal === "function") {
      dialog.showModal();
    } else {
      dialog.setAttribute("open", "");
    }
    document.body.classList.add("has-lightbox");
    closeBtn.focus();
  }

  function closeLightbox() {
    if (typeof dialog.close === "function") {
      dialog.close();
    } else {
      dialog.removeAttribute("open");
    }
  }

  triggers.forEach(function (trigger, index) {
    trigger.addEventListener("click", function (event) {
      // Biarkan perilaku bawaan (buka gambar) bila JavaScript gagal.
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      openLightbox(index);
    });
  });

  closeBtn.addEventListener("click", closeLightbox);

  navButtons.forEach(function (button) {
    button.addEventListener("click", function () {
      show(current + Number(button.getAttribute("data-dir")));
    });
  });

  // Klik pada area gelap di luar kartu menutup lightbox.
  dialog.addEventListener("click", function (event) {
    if (event.target === dialog) closeLightbox();
  });

  dialog.addEventListener("close", function () {
    document.body.classList.remove("has-lightbox");
    image.removeAttribute("src");
  });

  dialog.addEventListener("keydown", function (event) {
    if (event.key === "ArrowLeft") {
      event.preventDefault();
      show(current - 1);
    } else if (event.key === "ArrowRight") {
      event.preventDefault();
      show(current + 1);
    }
  });
})();
