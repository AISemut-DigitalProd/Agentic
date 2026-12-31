const PAGES_MANIFEST = [
  'model_editor_provider',
  'model_editor_list',
  'model_editor',
  'model_keys',
  'pages_models',
  'pages_doctor',
  'pages_mcp',
  'pages_mcp_import',
  'pages_skills_transfer',
  'pages_skills',
  'pages_export',
  'pages_egress',
  'parental_policy',
  'parental_queue',
  'parental_manage',
  'pages_parental',
  'pages_profiles',
  'pages_accounts',
  'pages_site_notes',
  'pages_user_profile',
  'pages_gateway',
  'pages_llm_catalog',
  'pages_llm',
  'memory',
  'hot_bookmarks',
  'automation_common',
  'goals_board',
  'schedules',
  'watch_pages',
  'pages_rollback',
  'pages_replay',
  'recorder_button',
  'pages_runs',
  'pages_memory',
  'pages_history',
  'pages_usage',
  'pages_approvals',
  'settings_curator',
  'pages_settings',
  'pages_cli_agents'
];
const PAGES_SCRIPT_DIR = 'js/';
const PAGES_SCRIPT_EXTENSION = '.js';

PAGES_MANIFEST.forEach(name => {
  document.write('<script src="' + PAGES_SCRIPT_DIR + name + PAGES_SCRIPT_EXTENSION + '"></scr' + 'ipt>');
});
