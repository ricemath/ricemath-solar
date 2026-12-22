/* NASA Eclipse Web Site -- footer part 2 of the sandwich (Phase-0 refresh, DRAFT pending gate R1)
 *
 * CONTRACT: begins by CLOSING the <li>Last Updated: element left open by footer-1.js
 * (the page's literal date text sits between the two files), then closes
 * #nasafootlinks, #nasafoot, #singlecolumn, #contentwrapper in that order.
 */

document.write('</li>');
document.write('   </ul>');
document.write('   </div>');
document.write('   </div>');
document.write('</div>');

/* NASA print footer (shown by nasa-print.css only) */
document.write('<div id="pfoot">');
document.write('<p>Eclipse predictions by Fred Espenak (1953&#8211;2025), NASA GSFC Emeritus<br />Responsible NASA Official: Alex Young (c.a.young@nasa.gov)');
document.write('<br />Heliophysics Science Division, Code 670<br />NASA Goddard Space Flight Center<br />Greenbelt, MD 20771, USA</p>');
document.write('</div>');
