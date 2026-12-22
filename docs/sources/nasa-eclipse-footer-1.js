/* NASA Eclipse Web Site -- footer part 1 of the sandwich (Phase-0 refresh, DRAFT pending gate R1)
 *
 * CONTRACTS:
 *  - Uses the GLOBAL `path` set by header.js.
 *  - 1,996 pages call footer-1.js, then supply a LITERAL date in the page, then call
 *    footer-2.js. This file MUST end having written an OPEN  <li>Last Updated:
 *    element; footer-2.js closes it. Do not "fix" this -- the dates live in the pages.
 *  - Emits #footmenu, #nasafoot, #nasafootplus, #nasafootlinks, .smallfoot.
 *  - File must stay pure ASCII: pages decode injected markup with their own (often
 *    ISO-8859-1 or undeclared) charset, so typographic characters go in as entities.
 *
 * CHANGES vs legacy: memoriam band for Fred Espenak replaces the two mailto lines
 * (ADR-004 -- wording DRAFT until R1); markup bugs fixed (stray </a>, unclosed
 * attributes); dead "Last Updated" computation removed (it was never emitted).
 */

if (typeof path === 'undefined') { var path = ''; }

/* Bottom navigation bar REMOVED (owner-directed 2026-08-06, ADR-008). The five-item
 * #footmenu duplicated the masthead nav except for its "Resources" entry, which was the
 * only route to resource.html for JavaScript-enabled visitors -- every archive page's
 * own link to that page sits inside <noscript>. See ADR-008 for the disposition.
 * The shared #menu/#footmenu CSS stays: #menu still uses it. */

/* In memoriam -- ADR-004 (wording option 1; dates pending owner confirmation at R1) */
document.write('<div id="memoriam">');
document.write('<p>Eclipse predictions and this site&#8217;s five-millennium archive are the work of <strong>Fred Espenak (1953&#8211;2025)</strong>, NASA GSFC Emeritus &#8212; &#8220;Mr.&nbsp;Eclipse.&#8221; This site is maintained in his memory.</p>');
document.write('</div>');

/* NASA footer */
document.write('<div id="nasafoot">');
/* USA.gov link REMOVED (owner-directed 2026-08-06, ADR-008). This slot held the retired
 * FirstGov wordmark, which ADR-007 replaced with a USA.gov text link; the owner has since
 * removed it entirely. NOTE: digital.gov's required-links policy lists USA.gov among the
 * links federal public websites are expected to carry -- recorded in ADR-008 as an
 * accepted owner decision, not an oversight. */
document.write('   <div id="nasafootplus">');
document.write('   <ul class="smallfoot">');
/* Organisational address (ADR-011). "Code 670" dropped; the Science and Exploration
 * Directorate line added above Goddard, so the three lines read up the org chart:
 * division -> directorate -> centre. Each is linked to its own current page. */
document.write('      <li>+ <a href="https://science.gsfc.nasa.gov/heliophysics/" target="_blank" rel="noopener">Heliophysics Science Division</a><br />');
document.write('      <a href="https://science.gsfc.nasa.gov/" target="_blank" rel="noopener">Science and Exploration Directorate</a><br />');
document.write('      <a href="https://www.nasa.gov/goddard/" target="_blank" rel="noopener">NASA Goddard Space Flight Center</a><br />Greenbelt, MD 20771, USA</li>');
document.write('      <li>+ <a href="https://www.nasa.gov/privacy/" target="Privacy">Privacy Policy and Important Notices</a></li>');
document.write('   </ul>');
document.write('   </div>');
/* Footer insignia: same vendored vector asset as the masthead (ADR-007), replacing the
 * 51x48 nasa-foot-nasa.gif which looked soft beside the SVG in the header. */
document.write('   <a href="https://www.nasa.gov/" target="_blank" rel="noopener"><img id="nasafootr" src="' + path + 'style/nasa-insignia.svg" width="110" height="92" alt="NASA" /></a>');
document.write('   <div id="nasafootlinks">');
document.write('   <ul class="smallfoot">');
document.write('      <li>Responsible NASA Official: <a href="mailto:c.a.young@nasa.gov">Alex Young</a></li>');
/* OPEN-ELEMENT CONTRACT: the page's literal date text follows; footer-2.js closes the li */
document.write('      <li>Last Updated: ');
