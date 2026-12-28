// The button of the sample picture on the page of the Joomla module. It gives the picture to the
// module as a visitor does, through the module's own file field: the module reads it like any other
// file. The picture comes from this site, and nothing is sent.
const button = document.getElementById('scan-sample');
const picture = document.getElementById('sample');
const module = document.querySelector('[data-qrbs-root]');
const field = module.querySelector('input[data-qrbs="file"]');

button.addEventListener('click', async () => {
  const address = picture.currentSrc || picture.src;
  const response = await fetch(address);
  const file = new File([await response.blob()], address.split('/').pop(), { type: 'image/webp' });
  const chosen = new DataTransfer();
  chosen.items.add(file);
  field.files = chosen.files;
  field.dispatchEvent(new Event('change', { bubbles: true }));
  // On a phone the module is above the picture: its answer comes back into view.
  if (module.getBoundingClientRect().top < 0) {
    const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
    module.scrollIntoView({ block: 'start', behavior: calm ? 'auto' : 'smooth' });
  }
});
