const ESTOP_BUTTON_ID = 'agentEstop';
const ESTOP_BANNER_ID = 'estopBanner';
const ESTOP_RELEASE_ID = 'estopRelease';
const ESTOP_ENGAGED_CLASS = 'on';
const ESTOP_LABEL_IDLE = 'E-Stop';
const ESTOP_LABEL_ENGAGED = 'E-Stop active';
const ESTOP_TITLE_IDLE = 'Stop all agent activity now';
const ESTOP_TITLE_ENGAGED = 'E-Stop active, click to release';
const ESTOP_RELEASE_TITLE = 'Release emergency stop?';
const ESTOP_RELEASE_BODY = 'Agents and scheduled automations will be allowed to run again.';
const ESTOP_RELEASE_LABEL = 'Release E-Stop';

const ESTOP_STATE = { engaged: false };

function estopRender(engaged) {
  ESTOP_STATE.engaged = engaged;
  const button = document.getElementById(ESTOP_BUTTON_ID);
  button.classList.toggle(ESTOP_ENGAGED_CLASS, engaged);
  button.title = engaged ? ESTOP_TITLE_ENGAGED : ESTOP_TITLE_IDLE;
  button.querySelector('span').textContent = engaged ? ESTOP_LABEL_ENGAGED : ESTOP_LABEL_IDLE;
  document.getElementById(ESTOP_BANNER_ID).hidden = !engaged;
}

function estopSend(engage) {
  send({ op: engage ? 'agentEstopOn' : 'agentEstopOff' });
}

function estopConfirmRelease() {
  pgConfirm(ESTOP_RELEASE_TITLE, ESTOP_RELEASE_BODY, ESTOP_RELEASE_LABEL, () => estopSend(false), 'primary');
}

document.getElementById(ESTOP_BUTTON_ID).onclick = () => ESTOP_STATE.engaged ? estopConfirmRelease() : estopSend(true);
document.getElementById(ESTOP_RELEASE_ID).onclick = estopConfirmRelease;
pgListen('estopStatus', payload => estopRender(!!(payload && payload.engaged)));
