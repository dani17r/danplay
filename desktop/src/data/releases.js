// @ts-check
// Las novedades de cada versión, cortas y para quien usa la app (lo que se
// enseña en «Acerca de DanPlay» → Novedades). El detalle técnico va en
// CHANGELOG.md; una prueba comprueba que cada versión de allí está aquí.
//
// `date` vacía: la versión aún no se ha publicado.
import { compareVersions } from '../utils/version.js'

/**
 * @typedef {Object} Release
 * @property {string} version
 * @property {string} date      AAAA-MM-DD, o '' si aún no se publicó
 * @property {string} summary   una línea
 * @property {string[]} items   lo nuevo, una frase cada cosa
 * @property {string[]} [phone] lo que cambia en la app del celular; vacío: nada
 *                              (la versión no se enseña allí). Sin él (las de
 *                              antes de la 1.46), se enseña entera.
 * @property {string} [phoneSummary]  la línea del celular, si es otra
 */

/** @type {Release[]} */
export const RELEASES = [
  {
    version: '1.51.1',
    date: '2026-12-10',
    summary: 'La app del celular, más segura y más rápida.',
    items: [
      'La app del celular busca sin releer el disco y trae la música del teléfono una sola vez.',
      'Una pista manipulada ya no puede colgar la app del celular ni leer otros archivos.',
      'En el celular, una carátula ya no echa los botones del reproductor fuera de la pantalla.'
    ],
    phoneSummary: 'Más segura y más rápida, y varios arreglos de diseño.',
    phone: [
      'Buscar es inmediato: ya no se relee cada pista en cada tecla, ni la música del teléfono entera.',
      'La onda de una canción del teléfono se saca una vez, y al acercarla se ve el trozo de verdad.',
      'Una pista manipulada no puede colgar la app ni leer otros archivos, y ninguna web se carga dentro.',
      'El enlace de Telegram se abre en Telegram.',
      'Con carátula, el reproductor entero ya no deja fuera «Estudio», «Letra» y «Cola».',
      'Con la letra «Muy grande» no se cortan los botones, y en los temas claros se ve la barra de tiempo.'
    ]
  },
  {
    version: '1.51.0',
    date: '2026-12-10',
    summary: 'La app del celular, más cómoda: en horizontal, elegir varias, ordenar y más gestos.',
    items: [
      'El celular en horizontal se ve entero: el estudio con todas sus pistas y el reproductor en dos columnas.',
      'En el celular: elige varias canciones y mándalas de una vez a una lista, a favoritas o fuera.',
      'En el celular: ordena por título, artista, lo más reciente, tono, tempo o duración.',
      'En el celular: desliza la barra del reproductor a un lado para cambiar de canción.',
      'Sus novedades son ya solo las del celular, y la música del teléfono carga sin esperas.'
    ],
    phoneSummary:
      'Más cómoda: en horizontal, elegir varias, ordenar y cambiar de canción con el dedo.',
    phone: [
      'En horizontal (el teléfono en el atril) se ve entero: el estudio con todas sus pistas, el reproductor en dos columnas y más canciones en la lista.',
      'Elegir varias: en el ⋮ de la lista o de una canción. Luego, todas de una vez a una lista, a favoritas o fuera.',
      'Ordenar la lista por título, artista, lo más reciente, tono, tempo o duración.',
      '«Tocar todo» y el aleatorio, en todas las vistas.',
      'Desliza la barra del reproductor a un lado para pasar a la siguiente o volver a la anterior.',
      '«Quitar del reproductor» (en su ⋮) lo deja sin nada sonando, y «atrás» cierra primero la cola.',
      'La música del teléfono, aunque sean miles de canciones, se pinta según bajas.',
      'En pantallas pequeñas ya no se corta ningún botón, y la ficha avisa si la canción no trae letra.'
    ]
  },
  {
    version: '1.50.0',
    phone: [],
    date: '2026-12-09',
    summary:
      'Baja listas enteras con tu sesión de YouTube y arregla las listas del chat fila a fila.',
    items: [
      'Entra en YouTube desde la app (Ajustes → Sesión de YouTube) y deja de pedirte que no eres un robot.',
      'Si YouTube frena una descarga, espera y lo reintenta solo.',
      'En la tabla de una lista: «Es esta» da por buena una dudosa y «Bajar de YouTube» baja las marcadas.',
      'Ctrl+Z y Ctrl+Shift+Z deshacen y rehacen en la caja del chat.',
      'Una X en el reproductor quita lo que suena; «Descartar» ahora es «Limpiar».',
      'El chat entiende «las dudosas están bien, descarga las que faltan» a la primera.'
    ]
  },
  {
    version: '1.49.1',
    phone: [],
    date: '2026-12-09',
    summary: 'La barra al preparar una canción para el celular ya no vuelve atrás.',
    items: [
      'Al preparar una canción con sus pistas para el celular, la barra de avance llega al final sin saltos atrás.'
    ]
  },
  {
    version: '1.49.0',
    phone: [],
    date: '2026-12-09',
    summary:
      'El asistente entiende mejor tus listas: el artista cuenta y verifica lo que escribiste.',
    items: [
      'Con el mismo título, otro artista es otra canción: te propone bajar la del que escribiste.',
      'Entiende artistas mal escritos, pegados, incompletos o en siglas (MSM, Generasión…).',
      '«Verifica la lista» compara con todo lo que pegaste, aunque fuera en varias tandas.',
      'Ya no se salta líneas largas ni falla con Gemini al pedir varias cosas a la vez.',
      'Si YouTube frena las descargas, te lo explica en castellano.'
    ]
  },
  {
    version: '1.48.0',
    phone: [],
    date: '2026-12-09',
    summary: 'Las canciones que abres desde el explorador suenan sin abrir el reproductor.',
    items: [
      'Doble clic en una canción: suena con las de su carpeta, sin que salga la ventana.',
      'Se controla desde la bandeja o los botones de música; se apaga en Ajustes.'
    ]
  },
  {
    version: '1.47.3',
    phone: [],
    date: '2026-12-09',
    summary: 'Vuelven los instaladores de Linux, Windows y macOS.',
    items: [
      'Los paquetes de escritorio se pueden hacer aunque falle la descarga de una biblioteca de Microsoft.'
    ]
  },
  {
    version: '1.47.2',
    phone: [],
    date: '2026-12-09',
    summary: 'Dependencias al día con sus arreglos de seguridad.',
    items: ['Dos dependencias internas suben a versiones que corrigen fallos de seguridad.']
  },
  {
    version: '1.47.1',
    phone: [],
    date: '2026-12-09',
    summary: 'El selector de modelos del chat ya no se queda cargando.',
    items: [
      'La lista de modelos aparece en pocos segundos: lo que aún no ha contestado se completa al volver a abrirla.',
      'El chat vuelve a recomendar un modelo capaz, no el más pequeño.'
    ]
  },
  {
    version: '1.47.0',
    phone: [],
    date: '2026-12-09',
    summary: 'Reenviar tras un error, copiar la conversación y la lista pegada la hace la app.',
    items: [
      'Si el asistente falla, el último mensaje tiene un botón «Reenviar» que vuelve a enviar tu pregunta.',
      'Se puede copiar la conversación entera o cada mensaje, y seleccionar el texto del chat.',
      'Con «crea esa lista», la app crea la lista pegada (o la completa) y dice qué canciones faltan.',
      'La lista de modelos del chat solo muestra los que contestan con herramientas.',
      'Los mandos de la lista no salen en las páginas, y los avisos de borrar empiezan en «Cancelar».'
    ]
  },
  {
    version: '1.46.0',
    phone: [],
    date: '2026-11-23',
    summary: 'La clave de IA se ve y se copia con un ojito, y Gemini usa herramientas sin fallar.',
    items: [
      'La clave de IA se puede ver con un ojito y copiar con un botón, en la ventana de la clave y en el chat.',
      'Con Gemini, el asistente usa sus herramientas: antes Google rechazaba el resultado.',
      'El aviso del chat abre las opciones de la IA ahí mismo, sin llevar a Ajustes.',
      'Las barras de desplazamiento salen solo donde el contenido no cabe.'
    ]
  },
  {
    version: '1.45.0',
    date: '2026-11-23',
    summary:
      'Un sonido que se recupera solo, un estudio más fluido y un paquete mucho más pequeño.',
    items: [
      'Si algo falla dentro del sonido o unos cascos se desconectan, la música vuelve sola en vez de quedarse muda.',
      'La aguja del modo estudio avanza suave, y «Grande» y el zoom de la onda van más fluidos.',
      'Guardar el estudio ya no reescribe el archivo de audio a cada cambio, y poner una estrella es al momento.',
      'Las canciones con muchas pistas cargan más rápido, y las de 96 o 192 kHz conservan sus agudos.',
      'yt-dlp se instala solo la primera vez que bajas algo de YouTube, y el instalador pesa unos 60 MB menos.',
      'El asistente pide permiso antes de cambiar una lista si acaba de leer algo de internet.',
      'En una pantalla grande la interfaz se agranda sola, y se puede apagar en Ajustes.',
      'El modo estudio, por pestañas: la velocidad y el tono, el clic, los marcadores y las notas.',
      'El panel del estudio se puede fijar, o dejar que se abra encima de la onda.',
      'En el chat, un botón de opciones deja cambiar el modelo y pegar la clave de la IA sin salir.'
    ]
  },
  {
    version: '1.44.1',
    date: '2026-11-16',
    summary: 'Al dar play, la canción y el clic arrancan a la vez, sin cuenta ni espera.',
    items: [
      'Se quitó la «Cuenta» de uno o dos compases que retrasaba la entrada de la canción cada vez que dabas play.',
      'Probar un tramo del clic con «Oír el tramo» suena al momento, con las pistas o sin ellas.'
    ]
  },
  {
    version: '1.44.0',
    date: '2026-11-16',
    summary:
      'Arreglar el clic a mano sin ir pulso a pulso: deshacer, elegir varios y poner el tempo de un tramo.',
    items: [
      'Ctrl+Z y Ctrl+Mayús+Z deshacen y rehacen lo que cambias del clic manual de la canción.',
      'Elige varios pulsos (clic, Ctrl, Mayús o una caja) y llévalos juntos o estíralos desde un extremo.',
      '«Tempo y onda»: escribe el tempo de un tramo y pégalo a los golpes del audio solo donde de verdad pegue.',
      'Ver los golpes de la canción sobre la onda, con un imán que pega el pulso al golpe al arrastrar.'
    ]
  },
  {
    version: '1.43.0',
    date: '2026-11-16',
    summary:
      '«Re-analizar» mira el audio y afina el clic; Manual y Automático se alternan sin perder nada.',
    items: [
      '«Re-analizar» mide los golpes y pone el clic encima de cada uno (iba de 5 a 18 ms tarde en las pruebas).',
      'Los modos son Automático, Manual (lo que mueves tú) y Tempo fijo, y cambiar de uno a otro no pierde nada.',
      'En Manual, «Re-analizar» respeta las zonas que moviste a mano y rehace el resto con el análisis nuevo.',
      'La onda marca en ámbar los tramos donde el clic es una suposición.'
    ]
  },
  {
    version: '1.42.0',
    date: '2026-11-16',
    summary:
      'El clic sigue los cambios de tempo, la guía sale de la letra y el cifrado, y suena recién instalada.',
    items: [
      'El clic sigue a las canciones que cambian de tempo: un final más lento, un popurrí, una subida.',
      'Los compases de 6/8 y de 2/4 se detectan, y el «1» cae donde toca al elegirlos a mano.',
      'La guía automática sale de la letra y del cifrado, con los nombres de las partes, y la voz entra a tempo.',
      'Un .danpista se abre también en la PC, con doble clic o con «Abrir DanPista».',
      'Recién instalada en Linux, suena: el paquete trae lo que le hace falta y avisa si falta algo.',
      'Un M4A, y los .mp3 que son MP4 de YouTube, suenan al momento, sin esperar a ffmpeg.',
      'Entre canciones ya no hay hueco: la siguiente se prepara mientras suena la anterior.',
      'Ajustes: conservar el timbre de la voz al cambiar el tono (sin el efecto «ardilla»).',
      'Cada salida de audio recuerda su reparto, y si faltan canales no se queda muda.',
      'Poner una estrella o guardar el estudio ya no recarga la lista ni escanea la biblioteca.',
      '«Re-analizar» el clic ya hace lo que dice, y la batería separada rellena sola los huecos del clic.',
      'Un FLAC 5.1 suena con su canal central, y un archivo dañado ya no corre la canción.',
      'Las pistas separadas se pueden guardar en Ogg Vorbis: pequeñas y sin espera.',
      'La ventana grande se aprovecha, y el modo estudio cabe entero también a 768 px de alto.',
      'Si un cifrado no dice el tono, se deduce de sus acordes y se enseña como «deducido».',
      'En el celular, el clic y la guía de una secuencia ya no suenan con la música.'
    ]
  },
  {
    version: '1.40.1',
    date: '2026-10-24',
    summary: 'Por dentro, más ordenada; y unos arreglos que se notan.',
    items: [
      'Al mejorar las pistas mientras suena, el clic sigue cuadrando con los golpes.',
      'Editar la ficha de una canción sin año ya no escribe «None» como año.',
      'Los avisos de lo que falla salen en castellano.',
      'Bajar de YouTube justo después de poner al día yt-dlp ya no falla.'
    ]
  },
  {
    version: '1.40.0',
    date: '2026-10-23',
    summary: 'Por dentro, nueva: más rápida, más ligera y sin programas aparte.',
    items: [
      'Abre antes: lo que se ve llega primero y lo demás se carga mientras la usas.',
      'Gasta menos memoria: un proceso menos y la ventanita y la proyección, solo al usarlas.',
      'Recorrer tus carpetas, hasta cuatro veces más rápido.',
      'Separar en pistas gasta unos 300 MB menos.',
      'yt-dlp se pone al día solo desde Descargas.',
      'Arreglado: si borrabas la base con la app abierta, ya no se queda sin poder guardar.'
    ]
  },
  {
    version: '1.30.0',
    date: '2026-10-17',
    summary: 'Como una secuencia: L y R en cada carril, la guía automática y exportar claro.',
    items: [
      'L y R en cada carril (canción, pistas, clic y guías), con Est o Mono.',
      'El clic tiene su carril debajo de la onda, con su volumen y sus canales.',
      'Guía automática: anuncia la intro, las estrofas, los coros, el puente y los solos.',
      'Cambia la voz de las guías de un carril cuando quieras.',
      'Exportar, en una ventana: la canción, la mezcla o para el celular, con los canales si quieres.',
      'Con la onda bloqueada, «ir con un clic» para saltar igual.',
      'Un recorrido con animaciones que enseña el modo estudio.',
      'Menús cortos, con lo puesto marcado en color.'
    ]
  },
  {
    version: '1.28.3',
    date: '2026-10-17',
    summary: 'El celular: el estudio a la vista, las guías para oírlas y toda tu música.',
    items: [
      'Con un tramo, «Al acabar: parar» ya se ve y avisa al pararse (parecía una pausa sola).',
      'En el teléfono, la cabecera y la barra del tramo ya no se pisan.',
      '«Salidas» en la cabecera del estudio, con estéreo o mono para cada cosa.',
      'Las guías de la PC se oyen y se mezclan en el teléfono, carril a carril.',
      'La música del teléfono, también la de la tarjeta SD y la de Telegram o WhatsApp.'
    ]
  },
  {
    version: '1.28.2',
    date: '2026-10-16',
    summary: 'El modo estudio, más a mano: mandos sobre la onda, iconos y un editor de guías.',
    items: [
      'Escuchar una guía ya funciona en Linux (antes daba un error).',
      'Sonar, pausar, detener y saltar 5 s, encima de la onda.',
      'Iconos con su aviso al dejar el ratón encima, en vez de textos largos.',
      'Importa un audio corto como guía, hasta lo que dura la canción.',
      'Recorta lo grabado, ponle fundidos, quita el ruido y los graves, iguala el volumen.',
      'Cada guía se ve con su onda y lo que dura.',
      'El imán: las guías se pegan a los pulsos del clic, aunque cambie el tempo.',
      'Pulsa una guía de la lista y te lleva a ella en su carril.'
    ]
  },
  {
    version: '1.28.1',
    date: '2026-10-16',
    summary: 'Las guías en sus carriles, exportar con o sin guías y la onda a tu gusto.',
    items: [
      'En Linux vuelven la onda y separar en pistas (fallaban con canciones nuevas).',
      'Los paquetes de Linux traen ffmpeg, fpcalc y Deno: no hay que instalar nada.',
      'Guías en carriles, hasta seis, cada uno con su volumen y su salida.',
      'Las guías se ponen, se mueven y se cambian con la canción parada.',
      'Exporta la canción o las pistas, con las guías o sin ellas.',
      'Seis estilos para la onda: barras, bloques, rayitas, suave, contorno y reflejo.',
      'Ctrl + rueda acerca, Mayús + rueda recorre, la rueda sola baja el panel.',
      'Cada cosa, en estéreo o en mono, y solo las salidas de audio que tienes.'
    ]
  },
  {
    version: '1.28.0',
    date: '2026-10-16',
    summary: 'La pista y el metrónomo, listos para tocar en directo, y tus listas ya no se rompen.',
    items: [
      'Motor de audio nuevo: los tramos y el cambio a las pistas, sin cortes.',
      'El clic ya no se calla ni se salta: análisis nuevo en toda la biblioteca.',
      'Metrónomo más fuerte, con claves y charles, y tu propio clic hecho a mano.',
      '«Re-analizar…» el clic de toda la canción o solo de un tramo.',
      '«Salidas»: el clic y las guías por un lado y la música por otro, como una secuencia.',
      'Guías habladas: escritas (las dice una voz) o grabadas con tu micrófono.',
      'Separar en máxima calidad: percusión, voz y coros, guitarras, piano, órgano, teclados, cuerdas, metales y vientos.',
      '«Abrir secuencia»: las de MultiTracks y Loop Community, listas para tocar.',
      'Tus listas no se rompen: si mueves tu música o vuelves a bajar una canción, vuelve a su sitio.',
      'Lo tuyo (listas, estrellas, estudio) se guarda junto a tu música y se recupera solo.',
      'Si una canción de una lista desaparece, se queda como «No está» para buscarla o bajarla.',
      'Al borrar una canción, eliges si sale también de sus listas.',
      'Novedades, términos y condiciones y créditos, en «Acerca de DanPlay».',
      'En el celular: la música del teléfono, el volumen a mano, las salidas y las guías.'
    ]
  },
  {
    version: '1.27.0',
    date: '2026-10-14',
    summary: 'La app del celular, rehecha para los dedos.',
    items: [
      'Todo más grande y con más aire, y se llama DanPlay, como en la PC.',
      'Menú de lado con tus listas, las favoritas y los ajustes.',
      'Reproductor nuevo y modo estudio a la medida de la pantalla.',
      'Los mandos en la bandeja de Android y en la pantalla de bloqueo.'
    ]
  },
  {
    version: '1.26.0',
    date: '2026-10-14',
    summary: 'Lo que separas en la PC, ahora se estudia en el celular.',
    items: [
      'App nueva para Android con las canciones ya separadas.',
      'Cada pista con su volumen, el clic de la PC, velocidad y tono.',
      'Lo que dejaste puesto en el estudio de la PC viaja con la canción.'
    ]
  },
  {
    version: '1.25.0',
    date: '2026-10-11',
    summary: 'Clic automático, cambios sin cortes y «Transformar».',
    items: [
      'Cada canción trae su clic, y lo calculado ya no se pierde.',
      'De la canción a sus pistas sin corte, y fundido entre canciones.',
      '«Transformar» ordena tu carpeta canción por canción.',
      'El estudio a todo el alto, y movimiento suave en toda la app.'
    ]
  },
  {
    version: '1.24.1',
    date: '2026-10-11',
    summary: 'Arreglos del asistente.',
    items: ['Dos arreglos del asistente, y los paquetes de Mac también para Intel.']
  },
  {
    version: '1.24.0',
    date: '2026-10-10',
    summary: 'El asistente entiende la lista del domingo, y elegir varias es fácil.',
    items: [
      'Pega la lista de WhatsApp tal cual: el asistente la entiende.',
      'Busca primero en tu biblioteca y arma la lista con lo que hay.',
      'Botón «Seleccionar»: casillas y una barra para hacer cosas con varias.',
      'El reproductor ya no se corta cuando el disco está ocupado.'
    ]
  },
  {
    version: '1.23.0',
    date: '2026-10-07',
    summary: 'La ventana se adapta, y el reproductor tiene formas.',
    items: [
      'La ventana se adapta a cualquier tamaño.',
      'Reproductor a pantalla completa, media pantalla, columna, cuadrito o barra.'
    ]
  },
  {
    version: '1.22.0',
    date: '2026-10-07',
    summary: 'Un metrónomo más sentado.',
    items: ['Ya no se acelera ni mete golpes de más, y el «1» cae donde toca.']
  },
  {
    version: '1.21.0',
    date: '2026-10-07',
    summary: 'Acordes de verdad.',
    items: ['Los acordes y el tono salen de cifrados publicados por músicos, con su enlace.']
  },
  {
    version: '1.20.3',
    date: '2026-10-07',
    summary: 'Mantenimiento.',
    items: ['Todo al día por dentro; no cambia nada de lo que ves.']
  },
  {
    version: '1.20.2',
    date: '2026-10-03',
    summary: 'Windows sin ventanas negras.',
    items: ['Ya no se abren consolas al separar, descargar o analizar canciones.']
  },
  {
    version: '1.20.1',
    date: '2026-10-03',
    summary: 'Solo los modelos de IA que funcionan.',
    items: ['Al elegir el modelo de IA, solo salen los que tu clave puede usar.']
  },
  {
    version: '1.20.0',
    date: '2026-09-26',
    summary: 'Tus descargas, en su carpeta.',
    items: ['La primera vez que bajas algo, eliges dónde guardarlo.']
  }
]

// Una sola copia: la que carga el arranque sin las novedades.
export { compareVersions }

/**
 * Las novedades para la app del celular: de cada versión, lo suyo (`phone`).
 * Las que no cambian nada allí no salen; las de antes de apuntarlo, enteras.
 * @returns {Release[]}
 */
export function phoneReleases() {
  return RELEASES.filter((r) => !r.phone || r.phone.length).map((r) =>
    r.phone ? { ...r, summary: r.phoneSummary || r.summary, items: r.phone } : r
  )
}

/**
 * Las versiones que trajo una actualización: las posteriores a `seen` hasta
 * `current` (incluida). Sin `seen` (primera vez), ninguna.
 * @param {string} seen @param {string} current
 */
export function newSince(seen, current) {
  if (!seen) return []
  return RELEASES.filter(
    (r) => compareVersions(r.version, seen) > 0 && compareVersions(r.version, current) <= 0
  )
}
