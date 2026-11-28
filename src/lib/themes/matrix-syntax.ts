import type { ThemeRegistration } from 'shiki';

/** Syntax colours for the Matrix theme: shades of green, brighter for what matters more. */
export const MATRIX_SYNTAX: ThemeRegistration = {
  name: 'gicio-matrix',
  type: 'dark',
  colors: { 'editor.background': '#000000', 'editor.foreground': '#00ff41' },
  tokenColors: [
    { settings: { foreground: '#00e63a' } },
    { scope: ['comment', 'punctuation.definition.comment'], settings: { foreground: '#14802f', fontStyle: 'italic' } },
    { scope: ['keyword', 'storage', 'keyword.control', 'storage.modifier'], settings: { foreground: '#c4ffd2', fontStyle: 'bold' } },
    { scope: ['string', 'string.quoted', 'string.template'], settings: { foreground: '#8dffa8' } },
    { scope: ['constant', 'constant.numeric', 'constant.language', 'constant.character'], settings: { foreground: '#d4ff00' } },
    { scope: ['entity.name.function', 'support.function', 'meta.function-call'], settings: { foreground: '#5dffa0' } },
    { scope: ['entity.name.type', 'entity.name.class', 'support.type', 'storage.type', 'entity.name.namespace'], settings: { foreground: '#3ddc84' } },
    { scope: ['variable', 'variable.parameter', 'variable.other'], settings: { foreground: '#00ff41' } },
    { scope: ['entity.other.attribute-name', 'meta.attribute', 'entity.name.tag'], settings: { foreground: '#9cff57' } },
    { scope: ['punctuation', 'keyword.operator', 'meta.brace'], settings: { foreground: '#19b843' } },
    { scope: ['invalid'], settings: { foreground: '#ff3b3b' } },
  ],
};
