class ShadowHost extends HTMLElement {
  connectedCallback() {
    const root = this.attachShadow({ mode: 'open' });
    const button = document.createElement('button');
    button.textContent = 'Shadow action';
    root.append(button);
  }
}

customElements.define('shadow-host', ShadowHost);
