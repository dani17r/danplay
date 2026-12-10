# Cambios

Lo que cambia en cada versión que se entrega. El detalle de por qué está
hecho así, en [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## 1.51.1 — en preparación

Lo que cambió después de la 1.51.0: un repaso de seguridad, rendimiento y
diseño de la app del celular.

### Seguridad

- **La portada de una pista solo puede ser su portada.** El `pista.json` se
  guarda tal cual llega, y un `cover` con «..» o una ruta entera servía
  cualquier archivo que la app pudiera leer. Y tiene tope de tamaño (12 MB):
  se lee entera a memoria cada vez que la lista la enseña, y una de 1,4 GB de
  ceros (1,5 MB dentro del ZIP) cerraba la app en cada arranque. En la
  notificación de Android se reduce por su lado más largo.
- **Un `.danpista` no puede traer más partes de las que el motor suena (32)
  ni la misma dos veces,** y cada parte tiene tope (400 MB, como en la PC).
- **Dentro de la app no se carga ninguna web de fuera.** El enlace de
  Telegram de «Acerca de» sustituía la app por esa web, que tenía a mano los
  puentes de Android (la lista de la música del teléfono). Ahora se abre
  fuera, en Telegram o en el navegador.
- **Lo que llega por «Abrir con» se copia con tope,** antes de saber si es
  una pista, y el filtro ya no se ofrece a los navegadores.

### Rendimiento

- **Buscar ya no relee el disco.** Cada tecla abría el `pista.json` de todas
  las pistas (tres veces cada uno), su tarjeta y el tamaño de cada parte; y
  abrir el menú, además, cada canción de cada lista. La lista se arma una vez
  y se rehace solo al importar, borrar o marcar una favorita.
- **La música del teléfono se trae una vez** y la búsqueda la filtra en la
  página: eran varios MB de JSON por tecla con miles de canciones.
- **La onda de una canción del teléfono se saca una vez.** Se decodificaba el
  archivo entero en cada petición (al acercarla o moverla, mientras suena).
- **La onda acercada es la del trozo.** Se ignoraba el trozo pedido y volvía
  la canción entera, pintada como si fuera el detalle.
- **Guardar el estudio de una canción del teléfono no frena la siguiente:** el
  índice se escribía al disco con el candado que usa el reproductor.
- **La lista y la cola repasan solo lo que cambia.** Cada toque volvía a
  comparar todas las filas pintadas, y la cola iba dentro del reproductor, que
  se repinta cuatro veces por segundo, con todas sus filas a la vez.

### Arreglado

- **Con una carátula de verdad, el reproductor entero la pintaba a todo el
  ancho** y echaba «Estudio», «Letra» y «Cola» fuera de la pantalla.
- **Con la letra «Muy grande»** los botones de la canción elegida se
  encogían hasta cortarse; el que no cabe baja a otra línea.
- **En los temas claros** el botón de la barra de tiempo no se veía (blanco
  sobre claro).
- **Una búsqueda vieja ya no pisa a la nueva** si llega más tarde.
- **«Lo más reciente»** ordenaba por la fecha de la carpeta, que cambia cada
  vez que se guarda el estudio; ahora, por la de cuando se trajo la pista.

## 1.51.0 — 2026-12-10

Lo que cambió después de la 1.50.0: la app del celular, repasada entera.

### Nuevo

- **El celular en horizontal** (el teléfono tumbado en el atril). Con 360 px
  de alto la cabecera y el reproductor se comían media pantalla: la lista
  enseñaba tres canciones, el estudio una pista de seis y el reproductor
  entero quedaba cortado. Ahora lo fijo es más bajo, el reproductor entero va
  en dos columnas (la carátula a un lado y los mandos al otro), la barra del
  estudio va en una fila y los carriles se ajustan al alto que queda.
- **Elegir varias canciones** (en el ⋮ de la lista o de una canción): un
  toque marca cada una, «Todas» las marca de golpe, y van de una vez a una
  lista, a favoritas o fuera. Para armar la lista del domingo sin ir canción
  por canción.
- **Ordenar la lista** por título, artista, lo más reciente, tono, tempo o
  duración (Mis pistas, Favoritas y la música del teléfono; una lista lleva
  su orden a mano). Se recuerda, y la cola sigue ese orden.
- **«Tocar todo» y el aleatorio en todas las vistas**, no solo en las listas.
- **Deslizar la barra del reproductor a un lado** pasa a la canción siguiente
  o vuelve a la anterior (hacia arriba sigue abriendo el estudio).
- **«Quitar del reproductor»** en su ⋮: se queda sin nada sonando, como la X
  del escritorio.

### Cambiado

- **Las novedades del celular son las del celular.** «Acerca de» enseñaba las
  de la PC (la sesión de YouTube, Ctrl+Z en el chat…), que allí no existen.
- **La música del teléfono se pinta por tramos** (120 canciones, y más según
  se baja): con miles, pintarlas todas de golpe dejaba la lista parada.
- **«Carpetas» y «Buscar música nueva»** pasan al ⋮ de la música del
  teléfono, que ahora también lleva «Tocar todo», el aleatorio y el orden.

### Arreglado

- **Pantallas de 320 px:** «Letra» se salía de la fila de la canción elegida,
  e «Ir con un toque» quedaba cortado en el estudio. Los tres botones de la
  onda van en una línea que se desliza, y no partidos en tres renglones.
- **«Atrás» con la cola abierta** cerraba el reproductor entero; ahora cierra
  la cola.
- **«Ir a…» desde el reproductor** lleva hasta la canción que suena: en una
  lista larga quedaba elegida, pero fuera de la vista.
- **Una lista vacía** no dejaba cambiarle el nombre ni borrarla: su cabecera
  solo salía con canciones.
- **La ficha sin letra ni acordes** salía vacía; ahora dice por qué y cómo
  traerlos de la PC.
- **«Doble toque en una canción para ponerla»** se decía también con «Un
  toque pone la canción» encendido.

## 1.50.0 — 2026-12-09

Lo que cambió después de la 1.49.1: lo que pediste tras probar el chat con la
vigilia, y dos cosas del reproductor.

### Nuevo

- **Entrar en YouTube para bajar listas enteras seguidas.** Sin sesión, tras
  varias descargas YouTube pide «confirmar que no eres un robot» y no deja
  bajar más durante un rato. En Ajustes → Sesión de YouTube (y en el botón
  que sale en el chat o en Descargas cuando pasa) se abre YouTube en una
  ventana de la app: entras con tu cuenta y se cierra sola. Desde ahí yt-dlp
  baja con tu sesión. También se puede usar la de un navegador del equipo
  (Firefox, Chrome…). Las cookies se guardan solo en este equipo y solo para
  su dueño; «Olvidar la sesión» las borra.
- **Si YouTube frena igualmente, la descarga espera y reintenta sola** (medio
  minuto y luego un poco más) en vez de fallar. Si sigue frenando, las que
  quedan se dan por falladas con el motivo, sin insistirle.
- **La tabla de una lista se arregla desde sus filas.** En las dudosas, «Es
  esta» la da por buena y la pone en la lista en su sitio. Las que faltan
  vienen marcadas para bajar, y las dudosas se pueden marcar si no son la que
  querías. «Bajar de YouTube» saca la tarjeta de siempre con lo encontrado, y
  al terminar cada una entra en su sitio de la lista.
- **Deshacer y rehacer en la caja del chat:** Ctrl+Z, y Ctrl+Shift+Z o
  Ctrl+Y. Si borras sin querer la lista que pegaste, vuelve. Tras enviar,
  Ctrl+Z devuelve lo enviado.
- **Una X en el reproductor para quitar lo que suena:** se queda sin nada.

### Cambiado

- **«Descartar» del reproductor ahora es «Limpiar»,** con una escoba: borra el
  historial de lo que abriste, sin tocar archivos ni listas.

### Arreglado

- **«Las dudosas están bien» ya no se lee como «compruébala».** El chat
  contestaba con otra comprobación a «las que faltan descárgalas y
  reemplázalas…, las dudosas están bien», y había que repetirlo. Ahora una
  orden de bajar o de reemplazar es de hacer, aunque diga «revisa»; y entiende
  «remplaza» con una sola «e».
- **El nombre de lo que se baja fuera de una lista** sale de lo que pediste,
  no del título del vídeo («Amor Sin Condicion Bethel Music - Reckless Love en
  Español Abels Worship»).

## 1.49.1 — 2026-12-09

Lo que cambió después de la 1.49.0.

### Arreglado

- **La barra al preparar una canción para el celular ya no vuelve atrás** al
  final: con dos pistas que terminaban a la vez, el último aviso podía llegar
  antes que el penúltimo.

## 1.49.0 — 2026-12-09

Lo que cambió después de la 1.48.0: el asistente entiende mejor las listas que
le pegas, a partir de la conversación de la vigilia.

### Nuevo

- **El artista decide si es la misma canción.** Con el mismo título, la de
  otro artista es otra canción: falta, y te propone bajar la del artista que
  escribiste (te dice cuál tienes). Si el artista que pediste solo sale de
  invitado, queda en duda. Los nombres se entienden como los escribe la
  gente: con una errata (Raiza/Raisa), pegados o separados (Generasión/Genera
  Sion), incompletos (Israel/Israel Houghton), en siglas (MSM/Miel San
  Marcos) y con «ft.», «&» o comas. «Sal 22» es «Salmo 22».
- **«Verifica la lista» la comprueba la app,** contra todo lo que escribiste
  en las distintas tandas («hazme una lista llamada vigilia…» y luego «agrega
  estas:»). Antes la comparaba solo con la última tanda y decía que sobraban
  las demás, o el modelo se inventaba el resultado.

### Arreglado

- **Líneas que no se tomaban por canción.** «El viene otra vez - Christine ft
  Alex Zurdo» o «La bondad De Dios - Church of the city» se quedaban fuera
  por largas. Y la propia petición («hazme una lista llamada vigilia…») ya no
  sale como «no tomé por canción»: da el nombre de la lista.
- **El error 400 de Gemini al pedir varias cosas a la vez.** Dos llamadas a
  herramientas en la misma respuesta se juntaban en una rota; Gemini la
  rechazaba («invalid argument») y el chat se quedaba sin contestar.
- **El nombre de lo que se baja de una lista** sale de lo que escribiste si el
  vídeo es ese: «Hillsong - United (Tomalo (de))» o «Felipe S. Santos -
  Marcos Brunet» ya no.
- **Cuando YouTube corta las descargas** («confirma que no eres un robot»), el
  chat lo explica en castellano y con qué hacer, en vez del mensaje en inglés
  (o de un «no se pudo leer el video» que no decía nada).

## 1.48.0 — 2026-12-09

Lo que cambió después de la 1.47.3.

### Nuevo

- **Las canciones que abres desde el explorador suenan sin abrir el
  reproductor.** Antes, cada doble clic (o «Abrir con DanPlay») ponía la
  ventana entera delante; ahora la canción suena, con las de su carpeta en
  cola, y la controlas desde el icono de la bandeja, la ventanita o los
  botones de música del sistema. Vale también con DanPlay cerrado: arranca
  sin ventana. Viene encendido; se apaga en Ajustes › «Abrir canciones con
  DanPlay» › «Sonar sin abrir el reproductor». La ventana sale igual si abres
  la pista de una secuencia (para ofrecer abrirla entera) o si tu escritorio
  no tiene bandeja (si no, no habría forma de volver a la app).

## 1.47.3 — 2026-12-09

Lo que cambió después de la 1.47.2.

### Arreglado

- **Los paquetes de escritorio ya no dependen de un solo servidor para ONNX
  Runtime.** El 23-nov la descarga de Microsoft no respondía y los paquetes de
  Linux, Windows y macOS de la 1.46.0 no se pudieron hacer (solo salió el de
  Android). Ahora, si no responde, se baja de una copia exacta (la misma suma
  sha256) en la versión `tools-onnxruntime` de este repositorio. La app no
  cambia.

## 1.47.2 — 2026-12-09

Lo que cambió después de la 1.47.1.

### Arreglado

- **Dependencias con avisos de seguridad.** `serde_json` sube a 1.0.157 y
  `cookie` a 0.18.3, que corrigen RUSTSEC-2026-0649, -0650, -0659 y -0594. La
  app hace lo mismo que antes.

## 1.47.1 — 2026-12-09

Lo que cambió después de la 1.47.0.

### Arreglado

- **El selector de modelos del chat ya no se queda cargando.** Comprobar la
  lista podía tardar más de un minuto: los modelos que no contestaban se
  volvían a probar cada quince minutos, y la lista no aparecía hasta que
  terminaban todos. Ahora la comprobación tiene 25 segundos como mucho; lo que
  no ha contestado se queda «sin comprobar todavía» y la siguiente vez se
  completa. Lo ya comprobado sale al momento, y lo que no contestó se recuerda
  una hora (antes, quince minutos).
- **La recomendación de chat ya no es un modelo ligero.** Al buscar modelos
  ligeros, «Gemini» contenía «mini» y se tomaba por uno de ellos: por eso el
  chat recomendaba el más pequeño.

## 1.47.0 — 2026-12-09

Lo que cambió después de la 1.46.0 que ya tienes instalada.

### Nuevo

- **Reenviar tras un error.** Si el asistente falla al contestar, el último
  mensaje tiene un botón «Reenviar»: quita el turno fallido y manda tu
  pregunta otra vez, sin volver a escribirla.
- **Copiar la conversación y cada mensaje.** «Copiar la conversación» copia
  lo que ves en pantalla (sin pasar por la red, que hacía que no se copiara),
  y cada mensaje tiene su botón de copiar. El texto del chat se puede
  seleccionar.
- **La lista pegada la hace la app.** Con «crea esa lista», DanPlay la crea
  (o la completa si ya existe) sin depender del modelo, y dice qué canciones
  entraron y cuáles faltan. Si solo la pegas, mira qué hay en tu biblioteca,
  te dice qué falta y pregunta qué quieres hacer.

### Arreglado

- **Gemini rechazaba la petición del asistente** cuando el aviso interno iba
  justo después de su respuesta. Ahora va como nota, y la petición se acepta.
- **La lista de modelos solo trae los que sirven.** Cada modelo se prueba con
  una herramienta del asistente; los saturados o sin cuota ahora mismo quedan
  fuera, con su motivo. Con el catálogo sin comprobar, el chat ya no ofrece
  nada. La recomendación no elige modelos ligeros para conversar.
- **Los errores del proveedor se entienden.** Un 503 («alta demanda») sale
  como «está saturado o caído ahora mismo», no como el JSON del proveedor.
- **El selector de modelos no rompe el panel del chat.** La lista flota encima
  y no empuja a los selectores de al lado.
- **Los mandos de la lista no salen en las páginas.** «Vista», el conmutador
  y «Transformar» solo aparecen con una lista. La densidad solo en la tabla y
  las filas; el tamaño de ficha solo en la cuadrícula.
- **Un Enter de más no borra nada.** En los avisos de peligro el foco empieza
  en «Cancelar», y un Enter fuera de los botones no acepta.
- **Descargas: se dice por qué fallan.** Si yt-dlp no deja el mp3, el aviso
  trae el motivo que dio, en vez de un «ffmpeg no dejó ningún mp3» sin más.
- **El título de la lista no cuenta como canción.** «*Domingo 34*» deja de
  aparecer como una pista que hay que buscar.

## 1.46.0 — 2026-11-23

Lo que cambió después de la 1.45.0 que ya tienes instalada.

### Nuevo

- **La clave de IA se puede ver y copiar.** La clave se escribía en un campo
  de contraseña: al pegarla solo se veían puntos, y no había forma de
  comprobar que había entrado. Ahora un ojito la enseña entera, y un botón la
  copia. Lo mismo en el panel del chat, donde se oculta al cambiar de
  proveedor.

### Arreglado

- **Gemini responde con herramientas.** Con una clave de Gemini, el asistente
  ejecutaba la búsqueda pero Google rechazaba el resultado de vuelta («missing
  a thought_signature»): la firma que Gemini manda con cada llamada se tiraba.
  Ahora vuelve con ella.
- **El modelo de conversación de Gemini por defecto** es el que contesta con
  tu clave (`gemini-4-hydrogen`): el anterior se quedaba sin respuesta.
- **El aviso del chat** («Opciones de la IA») abre las opciones en el propio
  chat, en vez de llevar a Ajustes.
- **Las barras de desplazamiento salen solo donde hace falta**: la franja de
  pestañas de «Acerca de» y el hilo vacío del asistente mostraban una barra de
  uno o dos píxeles, y la línea de tiempo del estudio otra en todos los
  tamaños.

## 1.45.0 — 2026-11-23

Una revisión entera de lo que no se ve: que el sonido no se quede mudo,
seguridad, rapidez, tamaño de descarga, la CI y limpieza. El plan, con el
porqué de cada punto, en
[docs/IMPROVEMENT-PLAN-2.md](docs/IMPROVEMENT-PLAN-2.md). Nada de esto se ha
podido oír: lo que cambia el sonido va respaldado por una medida dentro de
una prueba.

### Que no se corte el sonido

- **El sonido se recupera solo** si algo falla dentro del motor: un fallo en
  la vuelta de la salida sale en silencio y la salida se vuelve a abrir (antes
  callaba hasta reiniciar), un salto que tropieza con un archivo dañado ya no
  mata el hilo que decodifica, y una salida que deja de pedir muestras sin
  avisar (unos cascos Bluetooth colgados) se da por caída al segundo.
- **Al desenchufar unos cascos, la música vuelve por los altavoces al
  momento** (antes, hasta 750 ms de silencio).
- Las muestras que no son un número (un WAV dañado en coma flotante) ya no
  llegan al estirador ni a la tarjeta.
- El hilo de audio ya no pide ni suelta memoria en la cuenta, el relevo y el
  conversor de frecuencia; cambiar de canción ya no espera al hilo de la
  anterior (con un disco dormido, bloqueaba pausa y siguiente).
- **Las pistas a 96 o 192 kHz conservan sus agudos** y ya no dejan alias al
  pasarlas a 44,1 kHz (medido: un tono de 15 kHz a 192 kHz caía 1,56 dB y
  ahora 0,00; el alias de 30 kHz, de −30 a −101 dB). A 48 kHz no cambia nada.
- **Las canciones con muchas partes cargan unas tres veces más rápido**: las
  partes se abren a la vez (de 32 a 11 ms con siete), y con un tope de
  memoria por canción (256 MB en la PC, 64 en el celular).
- El estirador se compila con `-O3`: un 10 % menos de procesador, con la
  salida idéntica bit a bit.
- La siguiente canción ya no se abre 25 veces por segundo mientras suena la
  de antes (de 52 veces en 2 s a 1).
- La caché de convertidos (Opus, WMA…) ya no borra primero lo que más suena.
- En Windows, separar pistas y sacar el pulso van con prioridad baja.
- **En el celular**: tocar el mezclador ya no hace un hueco de unos 10 ms; si
  el reproductor se cae leyendo un archivo, se levanta solo y lo dice; y en
  pausa suelta la salida y deja de despertarse, que gasta batería.
- Prioridad de tiempo real para el hilo de audio: **medida y descartada**. Un
  banco nuevo (`real_output_under_load`, `engine/src/real_files.rs`) suena por
  la salida de verdad con el equipo cargado: con la carga real de separar (a
  `nice 10`) no hay ni un corte, en este equipo no se puede subir (no hay
  rtkit) y, donde sí, pone un tope de tiempo al proceso entero que podría
  cerrar la app.

### Seguridad

- **El asistente pide permiso antes de cambiar una lista o las etiquetas** si
  en ese turno acaba de leer algo de la web, de YouTube o una letra (un texto
  de fuera podría llevar órdenes escondidas); los resultados de la web le
  llegan recortados.
- Un proyecto de Ableton preparado a mala idea ya no puede cerrar DanPlay.
- El registro, la base y las claves de IA quedan solo para tu usuario, también
  los que venían con permisos de más de una copia anterior.
- La versión de yt-dlp que dice GitHub ya no puede nombrar una carpeta de
  fuera de la suya.
- ffmpeg lee siempre un archivo (`file:` delante), aunque se llame como uno de
  sus protocolos.
- La ventana de proyección solo puede leer del núcleo.
- Un título de cifrado con miles de paréntesis anidados ya no cuesta segundos,
  y el vigilante ya no sigue un enlace a otra carpeta hasta recorrer el disco.
- El `.m3u8` exportado ya no se rompe con un título con un salto de línea.
- El servidor de desarrollo corta los cuerpos en su tope y no espera siempre
  a las cabeceras.

### Más rápido

- **Guardar el modo estudio ya no reescribe el archivo de audio a cada
  cambio**: la base se guarda al momento y la etiqueta del archivo, al dejar
  la canción o el estudio (o a los 10 s de calma).
- **Poner una estrella, de 3 ms a 0,6**: la base ya no espera al disco en cada
  escritura (una conexión abierta la mantiene viva).
- Poner una estrella mientras DanPlay revisa la biblioteca ya no espera ni
  falla con el disco lento.
- Al abrir DanPlay la lista ya no se carga dos veces, y el catálogo de modelos
  de IA no se lee entero (de 81 a 0,04 ms).
- Miniaturas: servirlas ya no lee la ficha entera ni escribe en el disco, como
  mucho un ffmpeg por núcleo para hacerlas, y borrar las de muchas canciones
  ya no es cuadrático (5 000 entre 60 000: de 163 s a 0,6).
- El resto de la lista llega en una sola página de 20 000.

### La interfaz, más fluida

- **La aguja del modo estudio avanza suave**, sin saltos de un cuarto de
  segundo, y el estudio ya no se repinta entero con cada aviso de posición
  (la mitad de trabajo por aviso, y nada con el estudio oculto).
- «Grande» y el zoom de la onda van más fluidos (el peor fotograma de
  «Grande», de 155 a 72 ms).
- La cola entera ya no pinta miles de filas, la ficha con letra sincronizada
  no se repinta con cada aviso y la lista agrupada se ordena una vez.
- El recorrido del estudio y las novedades ya no se cargan al arrancar (el
  trozo del estudio, de 240 a 209 KB), y un `.danpista` abierto al arrancar
  ya no espera a la biblioteca.
- «Ir a lo que suena» se quita cuando la canción vuelve a estar a la vista.

### Paquetes más pequeños

- **El `.deb` pasa de 145 a unos 84 MB**: va en xz y ya no lleva yt-dlp.
- **yt-dlp se instala solo la primera vez que bajas algo de YouTube**, con su
  avance en Descargas, comprobando su suma; sin internet lo dice claro.
- Separar una canción gasta 100 MB menos de memoria (200 MB menos en máxima
  calidad), con el mismo resultado bit a bit.

### Lo nuevo de la pantalla y el estudio

- **En una pantalla grande, la interfaz se agranda sola**: a partir de la
  ventana de un portátil, todo crece en proporción (como mucho un 30 %), y se
  puede apagar en Ajustes › Apariencia.
- **El modo estudio, por pestañas por defecto**: la velocidad y el tono, el
  clic, los marcadores y las notas, cada una en su pestaña y a todo lo ancho.
  Con la chincheta el panel se queda fijo debajo de la onda; sin ella, la
  onda tiene todo el alto y la pestaña se abre encima. Las cuatro columnas
  siguen en «⋯».
- **Las notas, el modelo y la clave de la IA, en el propio chat**: un botón de
  opciones en la cabecera deja ver qué IA contesta, cambiar el modelo, saltar
  entre proveedores y pegar la clave sin salir del chat; y si no hay IA
  configurada, se elige ahí mismo.

### Para desarrollar

- La CI: todas las acciones fijadas por SHA, los paquetes se construyen solo
  con lectura y se publican aparte con `SHA256SUMS` y procedencia firmada, la
  etiqueta tiene que ser la versión, plazos y concurrencia, la versión de Rust
  fijada (`rust-toolchain.toml`, 1.100.0) y un perfil `ci` para las pruebas
  (sin LTO). Un commit de documentación ya no lanza las tres plataformas.
- ffmpeg 9.0.2 tiene una copia propia en una versión aparte del repositorio
  (`tools-ffmpeg-9.0.2`), por si el servidor de origen falla.
- Dependencias: Vite+ 1.5.0 y Vitest 5.1.0 (arreglan un aviso de su servidor
  de desarrollo), `sha2` 0.11, `rustix`, `async-executor` y `yoke-derive` al
  día, y `symphonia` sin los formatos que la biblioteca no usa.
- `StudyBar.vue` partido por áreas.
- Los documentos históricos (la migración, las pruebas de Python y el plan
  viejo), a `docs/historia/`.

## 1.44.1 — 2026-11-16

Dar play arranca todo a la vez. Con la «Cuenta» del clic puesta (uno o dos
compases), play desde pausa tocaba primero esos compases de clic y solo
después entraba la canción: 2 s con un compás a 120 bpm, 4 s con dos. Al
probar un tramo del clic a mano se pagaba en cada prueba, con la posición
quieta mientras tanto, y volver a pulsar play durante la cuenta la pausaba:
parecía que el reproductor se había parado.

Medido con «Sal 22 Te Amo» (las seis pistas separadas y su clic de 736
pulsos), el motor no tiene retardo propio: la canción entra a los 0,07 s de
dar play tras saltar a cualquier punto (0, 93, 241 y 330 s), y un bucle de 1 s
da 19 vueltas sin un solo corte. Lo que retrasaba era la cuenta. En modo
«Ajustar pulsos» la onda va a 60 fotogramas con la CPU frenada cuatro veces:
no hay cuelgue de la interfaz.

### Arreglado

- **Sin cuenta en el escritorio.** Play entra al momento, con o sin clic, en
  modo normal o con las pistas: ya no hay dónde elegir la cuenta, y lo que
  hubiera quedado guardado se ignora. Se corta en `usePlayback.js`
  (`forEngine`), el único sitio por donde pasan los ajustes del metrónomo
  hacia el motor, para que ningún llamador la vuelva a poner. El celular la
  conserva, y el motor sigue sabiendo contar: es cosa de su pantalla.
- Un banco de desarrollo (`real_start_latency`, `engine/src/real_files.rs`,
  no entra en la CI) mide cuánto tarda en sonar la canción con las partes de
  verdad, tras saltar y dar play, y si un bucle corto se corta.

## 1.44.0 — 2026-11-16

La 1.43.0 mejoró el desfase de casi toda «Sal 22 Te Amo», pero no donde la
música cambia de ritmo, y ahí ningún análisis puede saber a qué nivel quiere
el clic quien toca (de 241 a 270 s la batería solo golpea cada segundo: es el
mismo tempo con otra sensación). La salida es poder arreglarlo a mano rápido,
sin mover los pulsos de uno en uno. Eso es lo nuevo.

### Ajustar el clic a mano

- **Deshacer y rehacer** (Ctrl+Z, Ctrl+Mayús+Z o Ctrl+Y, y los botones de la
  barra), para todo lo que cambia el clic manual: arrastres, herramientas,
  «Re-analizar» en Manual y «Borrar el manual». Es el historial de la
  canción abierta (hasta 200 pasos): cambiar de canción lo vacía. Deshacer
  hasta «aún sin manual» devuelve el automático con su doble o mitad y su «1»
  corrido.
- **Elegir varios pulsos y llevarlos juntos**: clic, Ctrl+clic, Mayús+clic,
  o arrastrar una caja por la franja nueva de arriba de la onda. Arrastrar
  uno de los elegidos mueve todos con la misma separación; las asas de los
  extremos de la banda de lo elegido los estiran o los juntan con el otro
  extremo quieto, y mientras se arrastra se ve la cantidad (`+12 ms`) o el
  tempo (`76,3 bpm`). Las flechas corren lo elegido 5 ms (Mayús 1, Ctrl 25),
  Supr lo quita, Ctrl+A lo elige todo, y un imán opcional pega el pulso al
  golpe más cercano a menos de 12 ms al arrastrar.
- **Herramientas de lo elegido o del tramo A-B**: desplazar, repartir parejo,
  doble de pulsos, mitad, el «1» cada N, quitar, «Volver al automático en el
  tramo», «Oír el tramo» (lo pone de bucle) y ver el automático al fondo.
- **«Tempo y onda»**: elige un tramo, escribe su tempo (o «Buscar en la onda»,
  que lo afina cerca de lo escrito y da la fase) y pégalo a los golpes del
  audio **solo si pega**. Tres maneras de pegarse: solo la fase (no toca el
  tempo), siguiendo la onda (con rigidez), o a un tempo fijo ajustado; con
  margen, adelanto y fuente (la mezcla o la batería separada). Todo es una
  prueba hasta «Aplicar»: se ve en la onda, suena en el motor si se quiere y
  dice cuántos pulsos pegan («pegan 34 de 38, iba 14 ms tarde → a tiempo»). Si
  no pega, o si empeoraría lo que ya había, no mueve nada y lo dice.
- **Ver los golpes del audio sobre la onda**, de la mezcla o de la batería
  separada: `GET /api/song/{id}/beats/hits`.

### Comprobado con golpes reales

Con los de «Sal 22 Te Amo» salieron dos fallos que los golpes inventados no
enseñaban, y se arreglaron antes de entregar: buscar el tempo daba 60 donde el
clic iba bien a 120 (un tempo a la mitad de golpes fuertes siempre gana si se
mide la media; ahora se busca cerca del escrito y las mitades y dobles se
ofrecen con su apoyo, sin elegirse solas), y el tempo fijo ajustado empeoraba
un tramo que ya pegaba (93 % → 72 %) y se aplicaba igual. En el tramo de
241 a 270 s, un clic a 60 bpm cae sobre un golpe en el 97 % de los pulsos y uno
a 120, en el 50-64 %.

## 1.43.0 — 2026-11-16

La 1.42.0 no llegó a publicarse: todo lo suyo sigue más abajo, con lo que se
hizo antes. Lo nuevo es el clic de las canciones con mal tiempo:
«Re-analizar» miraba la misma salida de la red con otro modo y a menudo no
cambiaba nada (en «Sal 22 Te Amo», «con la batería separada» dio cero pulsos
movidos), y quien movía pulsos a mano no los veía reorganizarse con el
análisis nuevo.

### El clic

- **«Re-analizar» ahora mira el audio**: mide cada golpe de la canción (de la
  batería separada si la hay y encaja, o de la mezcla) y pone cada pulso del
  clic encima de su golpe. En una biblioteca de 25 canciones, el clic de la
  red caía de 5 a 18 ms después del golpe en 19 de ellas (mediana de -8 ms).
  Comprobado con la mitad de los pulsos sin usar, la mediana del desfase baja
  de 7,8 a 0,5 ms y ninguna canción empeora; y medido aparte con la batería
  separada de «Sal 22 Te Amo», de -15 a 0 ms en casi toda la canción. Tarda
  lo que ffmpeg en leer el audio (de 0,2 a 0,8 s). Los cambios de tempo de
  verdad se respetan: el de 120 a 90 bpm de esa canción (a 76 s) queda como
  estaba. «Arreglar huecos y saltos» ahora también arregla un intervalo
  suelto que ningún tempo explica (un pulso de menos, uno desplazado, uno
  doble). **El clic automático no cambia**: afina solo quien pulsa
  «Re-analizar». Se podría hacer automático (la medida lo justifica), pero
  cambiaría el clic de todas las canciones sin que nadie lo haya oído; falta
  decidirlo con el oído. Donde casi no hay batería que oír (en esa canción,
  de 241 a 270 s) apenas mejora: no inventa evidencia.
- **Los tres modos se llaman por lo que son**: «Automático» (lo que analizó
  DanPlay), «Manual» (lo que mueves tú en la onda, antes «Propio») y «Tempo
  fijo» (un tempo para todas las canciones, antes «A mano»: quien pulsaba «A
  mano» esperaba lo que había movido y recibía otra cosa). Cambiar de uno a
  otro no pierde ni mezcla nada: Manual trae tus pulsos, Automático lo último
  que analizó DanPlay. Manual sin clic propio lo dice, en vez de enseñar el
  automático sin avisar.
- **Re-analizar en Manual respeta lo que moviste**: al ajustar pulsos se
  guardan las zonas que tocaste (`own.touched`); el reanálisis deja tus
  pulsos en ellas, cose los de alrededor con el análisis nuevo y rehace todo
  lo demás. Un clic de antes de que se guardaran las zonas (como el de
  «Lavado») las deduce el núcleo de lo que se diferencia de la rejilla de
  entonces, y las guarda la primera vez. En Automático, el reanálisis solo
  toca el automático y dice dónde queda el Manual.
- **La onda marca dónde el clic es una suposición** (banda ámbar, de 5 s en
  adelante): tramos sin batería que marque, o con una regularidad que no
  sale de la música. Es evidencia, no un veredicto: en una canción suave
  puede ser casi todo.
- **El aviso de después cuenta lo que pasó**: «N pulsos afinados con el audio
  (X ms de media)», o por qué no cambió nada, y cómo caía el clic antes y
  después («14 ms tarde → 3 ms tarde»).
- **Arreglado**: una rejilla automática lenta que llegaba después de pasar a
  Manual se aplicaba encima de lo tuyo (ahora cada petición lleva su época y
  las tardías se descartan).

## 1.42.0 — 2026-11-16

La 1.41.0 no llegó a publicarse: todo lo suyo está aquí, con lo que se hizo
después.

### Lo que suena

- **Un MP4 suena tal cual, sin esperar a ffmpeg**: los M4A, y los `.mp3`
  que en realidad son MP4 (el audio que baja de YouTube: 18 de los 319 de
  una biblioteca), se pasaban a FLAC la primera vez que se abrían, con su
  espera. Ahora los lee el motor empezando en la misma muestra que ffmpeg
  (salta el retraso del codificador que el archivo dice en su lista de
  ediciones), y el clic cae donde lo calculó el núcleo. Comprobado con esos
  18 archivos de verdad: la misma longitud que con ffmpeg, el mismo encaje
  y entre 46 y 87 dB de relación señal/error. Lo que el motor no sabe leer
  (HE-AAC, un AAC de 5.1) se sigue pasando a FLAC. Y de probarlo con
  archivos reales salió un fallo que no veía ninguna prueba: tras llegar al
  final, un MP4 de esos se quedaba mudo al volver a empezar o al repetir un
  tramo del final.
- **Entre canciones ya no hay hueco**: la cola decía cuál venía después
  cuando la de ahora ya había acabado, y entre una y otra pasaba lo que
  tardara ir a preguntar (con algo que pasar por ffmpeg, más de medio
  segundo). Ahora la siguiente se prepara mientras suena la anterior y entra
  sola al acabar: de 33-38 ms de silencio a 3-8 en lo medido, y de 500 a
  1,5 ms si había que preparar la siguiente. Y con el fundido puesto, la
  canción que suena ya no se corta hasta doce segundos antes de acabar
  cuando la siguiente hay que preparar.
- **Conservar el timbre de la voz al cambiar el tono** (Ajustes ›
  Reproducción, apagado de fábrica): subir un tono 3 semitonos hace sonar la
  voz a «ardilla», y bajarlo, a «gigante». Con el interruptor, el estirador
  mantiene las resonancias de la voz en su sitio (medido con una voz
  sintética: a +4 semitonos, de ×1,25 a un 0-10 %). Cuesta algo más de
  cálculo y no se ha podido oír: si suena raro, se apaga.
- **Un FLAC 5.1 ya suena con su canal central** (la voz, casi siempre):
  solo sonaban los dos primeros canales. Baja a estéreo como lo hace ffmpeg.
- **Un archivo dañado ya no corre la canción ni pasa por acabado**: un
  trozo que no se puede decodificar queda en silencio y lo de después sigue
  en su sitio (antes se adelantaba hasta el golpe, con el clic corrido); un
  corte a mitad de archivo se dice en vez de darse por el final.
- **El final de la canción es el del audio y no el que dice el archivo**: un
  mp3 sin cabecera de duración se cortaba antes de su final (se perdía el
  último golpe), y una canción estirada perdía sus últimos 150 ms.
- **Los golpes del clic ya no acaban con un chasquido** (el cencerro, las
  claves y el charles acababan cortados en seco).
- **A otra velocidad, la canción entra a tiempo tras la cuenta**: con la
  velocidad distinta de 1× o el tono cambiado, la música entraba unos 90 ms
  tarde tras la cuenta de entrada. Y al pasar de la canción a sus pistas con
  salidas propias, el golpe que caía justo en el cambio se perdía.
- **Arreglado, una carrera al cargar una canción**: una de cada seis veces
  (en una prueba), el hilo que decodifica arrancaba antes de saber a dónde
  ir y toda la canción salía corrida entre 15 y 25 ms.
- **Se acabó el clic suelto al empezar cada canción**: con el clic en
  automático sonaba un golpe a 100 por minuto entre que cambiaba la canción
  y llegaba su rejilla.
- **Arreglado, entre una canción y otra**: la siguiente a veces no entraba
  sola, y la prueba que lo vigila fallaba una de cada veinte veces: el bucle
  del reproductor leía el estado del motor tres veces por vuelta y, si la
  canción acababa entre dos lecturas, se daba por acabada sin encadenar la
  siguiente o se dormía medio segundo.
- **Marcar una estrella o guardar el estudio en un M4A u Opus ya no lo
  convierte otra vez**: el convertido se llama como el audio del archivo, no
  como su tamaño y su fecha, que cambian al reescribir las etiquetas; y el
  de antes ya no queda huérfano.
- **Instalar ffmpeg con DanPlay abierto vale al momento**, sin reiniciar. Y
  **empezar a grabar una guía no congela la ventana** (hasta 5 s).

### El clic y la guía

- **Compás de 6/8 y de 2/4**: el detector solo sabía de 3 y de 4, así que un
  6/8 salía como 3 o como 4+2. Ahora prueba también el 2 y el 6, y para
  elegir otro que el 4 pide que sus «1» destaquen. En la biblioteca de
  referencia, 21 canciones que salían en 3 (a 134-172 por minuto) pasan a 6
  con más confianza (0,75-0,99) y 6 de las de 4 también; los pulsos y los
  huecos no cambian. Al elegir a mano un 6/8 o un 2/4, el «1» cae donde lo
  encontró el análisis. Las rejillas guardadas se rehacen solas.
- **La guía automática, con los nombres del cifrado**: lo que más se repite
  no es siempre el coro (en alabanza suele ser el puente). Si la canción
  tiene cifrado guardado y letra con tiempos, las partes salen con los
  nombres del cifrado, casados verso a verso con la letra («Puente» donde
  el cifrado dice «Puente»); si no casa con confianza, como antes. La voz de
  la guía ya no entra entre dos pulsos: entra en el «1» del compás anterior
  (o en el último pulso donde cabe), siguiendo el tempo.
- **Arreglado, en la guía automática**: no confunde las partes de una
  canción con las de otra si se cambia deprisa (cada canción tiene su
  propio trabajo), y espera al clic de la canción diciendo cuánto lleva en
  vez de partirla a ciegas en trozos de 2 s; si sale sin él, lo avisa.
  Además lee las pistas a la vez y recuerda lo leído (6 pistas de una
  canción de 6 minutos: de 1,24 s a 0,65 s, y a 0 al repetirla).
- **«Con la batería separada» enseña su avance**: pasaba la red por la
  batería dentro de la petición, 15-20 s sin decir nada. Ahora va por la
  cola, como el clic de siempre, y lo dice.
- **Al separar una canción, la batería rellena sola los huecos del clic**
  donde la banda sigue tocando (sin mover nada de lo que ya sonaba, ni tocar
  un tempo exacto, un clic propio ni lo que se ajustó a mano). En las diez
  baterías separadas de la biblioteca de referencia, una mejora (49 pulsos
  más en los últimos 21 s) y nueve quedan igual. Se deshace con
  «Re-analizar» › «Solo con la canción», y se apaga con
  `DANPLAY_CLICK_DRUMS=off`. Nadie lo ha oído.
- **El clic de un repertorio entero se prepara de una vez**, en segundo
  plano: antes la cola cabía seis y tiraba el resto sin avisar, y solo se
  preparaban las tres siguientes.
- **Con el tempo puesto a mano**, la onda, el imán de las guías, «Ajustar a
  los pulsos» y la guía automática siguen el clic que suena, y no la rejilla
  detectada (que es justo la que falló).
- **La carpeta del pulso se limpia sola** al escanear: lo que oyó la red de
  canciones borradas o cambiadas por fuera.

### La biblioteca

- **Poner una estrella o guardar el estudio ya no recarga toda la lista ni
  escanea la biblioteca**: cada escritura propia reescribía el archivo, dos
  segundos después la interfaz recargaba todo y el vigilante escaneaba. Con
  una estrella: de 2 recargas y 1 escaneo a ninguno. (Con la lista ordenada
  por estrellas, una canción puntuada se reordena en el siguiente refresco y
  no a los dos segundos.)
- **Un escaneo ya no pone a cero las estrellas, el tono ni lo corregido a
  mano** de los archivos que no admiten etiquetas.
- **Los `.mp3` que son MP4 ya guardan sus estrellas, listas y estudio en el
  archivo** (como un m4a, sin renombrarlos); los pocos que no se pueden
  escribir sin riesgo dicen que lo que se cambia queda solo en DanPlay.
  Guardar el estudio avisa, una vez por canción, si la etiqueta no se pudo
  escribir.
- **El tono, deducido de los acordes** cuando el cifrado no lo dice (se
  prueban los 24 tonos, pesando el primer acorde, el último y el más
  repetido, y la cejilla), y se enseña como «deducido». Acierta 52 de 54 en
  una tabla de canciones conocidas; no se ha podido medir con cifrados
  reales, y nunca pisa un tono dicho por el cifrado, la ficha o el archivo.
- **La lista sin agrupar ordena en castellano**, como la agrupada («Álvaro»
  con las A, la ñ después de la n).
- **Más ligera**: las canciones sin artista ya no se releen en cada escaneo,
  las carátulas ya hechas se sirven sin abrir el audio y «sin carátula» se
  recuerda, la migración de las guías de la 1.30 ya no recorre la base en
  cada arranque (con 20.000 estudios, de 95 ms a 0,8), el diario y el
  vigilante no despiertan varias veces por segundo con la app en reposo, un
  escaneo sin cambios no recorre las cachés de ondas y miniaturas (más de un
  segundo con 20.000 canciones), el estado de la app no se pide entero cada
  2 s, la sesión de la cola se guarda sin hacer esperar el cambio de
  canción, y el registro apunta las peticiones al núcleo que tardan medio
  segundo o más.
- **Si DanPlay se cierra de golpe, el detector de pulso y el separador se
  van con él**; y salir ya para el separador.

### La interfaz

- **Cada salida de audio recuerda su reparto**: había uno para todas, y lo
  que se había puesto para la interfaz de la iglesia se aplicaba a los
  cascos de casa (con la música por 3-4 en una salida de dos canales, no
  sonaba nada, y solo lo decía el cajón de «Salidas»). Ahora una salida sin
  reparto suena «todo junto», y si a la que suena le faltan canales para el
  suyo, suena todo junto y se avisa donde se está tocando.
- **Los tramos se guardan al milisegundo** (se redondeaban a la centésima,
  y «Ajustar a los pulsos» dejaba cada borde hasta 5 ms fuera de su pulso).
- **Con las pistas sonando, la onda de cada una se ve con detalle al
  acercar** (se veían a bloques justo al ajustar guías).
- **El clic derecho de una canción ya no ofrece pasarla a DanPista** (está
  en «Exportar…»); con varias elegidas, «Preparar N para el celular».
- **Una preferencia para el acento del clic** (Ajustes): «sin acento» estaba
  puesto a mano en 16 de las 22 canciones ajustadas. Vale para las que no
  tienen su compás ajustado; lo que se ponga en una canción manda siempre.
- **Con listas largas, los refrescos de fondo ya no mueven la lista**, y la
  lista se pide tras una sola ida y vuelta al núcleo al arrancar (antes,
  tres).
- **Las tarjetas del tono y del clic caben enteras en ventanas de 768 px de
  alto** (aprieta espacios, no texto; a 1536×864 y más, igual que antes).

### Lo que dejó rojo la CI al subirlo

Nada de esto salió en el equipo de desarrollo; lo encontró la CI al subir la
rama a `main`.

- **SQLite con un aviso de seguridad (RUSTSEC-2026-0459)**: el SQLite que
  lleva dentro `rusqlite` 0.40 tenía una vulnerabilidad publicada días
  después de la última subida. `rusqlite` pasa a la 0.42, con el parche.
- **Un bucle de la detección de acordes** que el clippy más nuevo (Rust
  1.100) no admitía; ahora recorre las tramas con un iterador, sin índices.
- **Las búsquedas por lotes de YouTube podían seguir preguntando un poco
  tras un bloqueo (429, «no eres un robot»)**: la ranura se soltaba antes de
  levantar la señal de corte, y un hilo que esperaba podía colarse justo
  entre las dos cosas. En un equipo cargado la ventana se alarga (falló una
  vez en macOS). Ahora la señal va antes.

### De la 1.41.0

- **El clic sigue a las canciones que cambian de tempo**: un final en vivo
  más lento, el paso de una canción a otra en un popurrí, una subida. La
  cadena de pulsos de toda la canción no podía seguir lo que se iba de su
  tempo y esos tramos se quedaban sin clic con la banda tocando; ahora cada
  uno tiene su propia rejilla, a su tempo. Donde la red duda (una parte
  libre) sigue sin clic, como debe.
- **Arreglado: el clic a contratiempo en toda la canción**. Si la intro iba
  medio pulso corrida y el final volvía a esa fase, se tomaba la canción
  entera por un tropiezo y se corría a la fase de la intro. Ahora manda la
  fase de la mayoría.
- **Más canciones a tempo fijo, y con clic de entrada**: los discos de
  estudio lentos (65-75 bpm) salían todos como «en vivo» por unos
  milisegundos, con sus huecos. Y a tempo fijo el clic entra ya antes del
  primer pulso (hasta dos compases) y llega hasta donde la banda deja de
  tocar a ese tempo. Medido en una biblioteca de 324 canciones (35,6
  horas): lo que se queda sin clic con pulso sonando baja de 2.587 a 1.024
  segundos, y las canciones con algún hueco así, de 73 a 25. Las rejillas
  guardadas se rehacen solas, sin volver a analizar nada.
- **Un `.danpista` se abre también en la PC**: hasta ahora solo lo sabía
  abrir la app del celular, así que lo que un compañero de la banda
  preparaba en su equipo no se podía abrir en otro. Con «Abrir DanPista»
  (en la barra de la izquierda), o abriéndolo con DanPlay desde fuera, la
  canción queda en la biblioteca como una más, con sus pistas separadas, su
  clic, lo del estudio (la mezcla, los tramos, los marcadores y las guías
  habladas), la letra y el cifrado. Si esa canción ya está en la biblioteca
  no se trae otra vez: se enseña la que hay. En Linux, con el `.deb`, también
  con doble clic desde el explorador (antes lo abría el gestor de archivos
  comprimidos: por dentro es un ZIP).
- **La guía automática, por la letra**: las partes de la canción salían
  solo de cómo suena, y con estrofa y coro sobre los mismos acordes los
  confundía (o llamaba «coro» al puente, por sonar más fuerte). Ahora, si
  la canción tiene letra con tiempos (la guardada, o la de LRCLIB de esa
  misma grabación, que se baja sola), salen de lo que se canta: lo que
  vuelve en más sitios de la canción es el coro; lo que no se repite, las
  estrofas (la misma cantada otra vez conserva su número); lo que aparece
  cuando el coro ya ha sonado dos veces, el puente; y donde no se canta, la
  intro, un instrumental o el final. Cada parte empieza en el «1» de su
  compás. Una secuencia usa las partes de su proyecto. Sin letra, el
  sonido, como antes, y el aviso dice de dónde salieron.
- **Arreglado, en la guía automática**: con el clic «sin acento» las partes
  caían hasta tres pulsos fuera de su sitio (se le daban compases
  inventados; ahora los pone el análisis), y pedida antes de que cargara el
  clic salía distinta, y peor.
- **Recién instalada, suena**: en un sistema recién instalado con PipeWire
  DanPlay «sonaba» sin dar error y no se oía nada, hasta instalar a mano
  `pipewire-alsa`. El motor saca el sonido por ALSA, y ALSA solo llega al
  servidor de sonido por ese puente. Ahora el `.deb` lo pide (apt lo instala
  solo), la app elige ella misma la salida del servidor de sonido en vez de
  fiarse de la que ALSA tenga por omisión, y si el puente falta lo dice al
  arrancar, ofrece instalarlo y lo avisa en la ventana. De paso, el `.deb`
  ya no pide `ffmpeg` ni `libchromaprint-tools` al sistema: van dentro, y se
  instalaban dos veces; y con el AppImage ya no se ofrece instalarlos.
- **«Re-analizar» el clic hace algo**: recalculaba y guardaba la rejilla
  nueva, pero ni la onda ni el clic cambiaban hasta pasar de canción (el
  aviso decía «arreglado» igual). Ahora suena y se ve al momento, y el aviso
  dice cuántos pulsos cambiaron de sitio, o que ninguno.
- **Un solo «Exportar…»** en el modo estudio: había dos (en el «⋯» del
  estudio y en el de las pistas) que abrían la misma ventana. Queda el del
  estudio, que con las pistas sonando abre ya con su mezcla elegida.
- **Arreglado, en el modo estudio**: al pasar de canción, la siguiente
  podía sonar sin sus guías o entera con «Pistas» encendido; saltando
  deprisa de una a otra, la velocidad o el tono de una caían sobre la
  siguiente; «Salir del modo estudio» callaba el clic, pero volvía él solo
  en la canción siguiente; el volumen del clic volvía al 80 % cada vez que
  se abría DanPlay (y en su carril paraba en 150 % aunque en el panel
  llegara a 300 %); exportar con el clic por encima del 200 % daba error;
  guardar una mezcla mientras se guardaba otra decía «Guardada» sin
  escribir nada; y ajustando pulsos a mano, el doble clic que añade un pulso
  quitaba además el tramo que hubiera.
- **La ventana grande se aprovecha**: Ajustes, Descargas y Entrada iban en
  una columna de 780 px con media ventana vacía al lado; ahora se reparten
  en dos columnas (tres en un monitor muy ancho). «Acerca de» y Novedades,
  en rejilla. La ficha en ventana pone la portada a un lado y los datos y
  la letra al otro, en vez de una columna estrecha con la portada tapándolo
  todo; la letra ya no va en una cajita con su propia barra. La búsqueda
  avanzada enseña sus quince campos de una vez. En ventanas anchas crecen
  el lateral, la ficha, la cola y el título del reproductor, y la lista
  fina gana la columna del álbum. Y con la ficha al lado, la tabla esconde
  antes las columnas de un número para que el título y el artista se lean
  enteros (sin la ficha, sigue enseñándolas todas como antes).
- **El modo estudio ya no corta sus mandos**: en la ventana de un portátil
  (1536×864) las tarjetas del tono y del clic quedaban cortadas por abajo,
  con cuatro filas de la lista encima. Ahora el estudio coge el alto que
  piden esas tarjetas si la ventana lo da (dejando un par de filas de la
  lista), y la onda sigue igual de alta.
- **El buscador enseña lo que cabe**: con cincuenta resultados enseñaba
  cinco y dejaba media ventana vacía debajo; ahora, los que quepan hasta el
  reproductor (hasta doce). Y «Todas las canciones» ya no se parte en dos
  líneas en el lateral mientras suena algo.
- **Arreglado**: los desplegables de abajo del menú «Vista» (tema, tamaño,
  forma de la ventana) se abrían hacia abajo y se salían de la ventana.
- **Una secuencia con muchas pistas ya cabe**: con veintitantas pistas la
  onda se comía el modo estudio entero y de las columnas de abajo
  (velocidad, clic, marcadores, notas) solo quedaba el título. Ahora los
  carriles se reparten el sitio que de verdad hay, el estudio pasa solo a
  todo el alto cuando son muchas, las columnas conservan siempre un alto
  que se puede usar y, si aun así no caben, los carriles se desplazan con
  la regla de los minutos a la vista. Con pocas pistas y en «Grande», al
  revés: los carriles y la onda crecen para llenar la pantalla.
- **Arreglado, en el clic**: con el clic parado el estudio decía «tempo a
  mano» y ofrecía «el de la canción» aunque la siguiera; con la velocidad
  cambiada, el tempo a mano se enseñaba sin la velocidad (a 0,8×, un 100
  suena a 80 y ponía 100) y «+» guardaba otro; la cuenta de entrada, con el
  clic apagado, empezaba siempre en «1» en vez de caer en el pulso de la
  canción; y ajustar pulsos a mano con ×2 o «el 1 es el siguiente» puestos
  los aplicaba dos veces (el clic al cuádruple, con la onda bien pintada).
- **Cambiar el tono de un cifrado, bien**: la lista de tonos solo tenía
  sostenidos (no se podía elegir Si bemol, Mi bemol ni La bemol) y era la
  misma para un cifrado en menor, que llevado «a Sol» quedaba en Sol menor
  con el título «G». Ahora van los doce tonos con su nombre de siempre y en
  el modo del cifrado; subiendo o bajando por semitonos, el tono de llegada
  y sus acordes se escriben como se escriben (de La, uno arriba es «Bb F Gm
  Eb», no «A# F G#m D#»); y la cejilla sugerida usa formas del modo del
  tono (para Si bemol mayor se proponían también formas menores) y sale
  también en tonos menores. En la PC y en el celular.
- **La salida de audio elegida vale desde que se abre DanPlay**: la salida
  y el reparto (el clic a un lado, la música al otro) solo se ponían al
  abrir el modo estudio; hasta entonces todo sonaba por la del sistema, y
  al abrirlo la salida se reabría a mitad de canción.
- **La velocidad** ya no se queda puesta de un día para otro: la del
  estudio se guarda con su canción y vuelve con ella, pero cerrando DanPlay
  con una canción al 70 % sonaba todo al 70 % al abrirlo. Y el botón de
  velocidad del reproductor pasa a la siguiente desde donde esté (desde un
  80 % puesto en el estudio saltaba al 50 %).
- **Un archivo dañado ya no deja mudo al reproductor**: si un archivo se
  rompía a media canción al leerlo, el reproductor se quedaba «sonando» en
  silencio, sin avanzar ni decir nada. Ahora la canción se acaba ahí, se
  dice cuál era y la lista sigue con la siguiente. Y si la lista llega sola
  a un archivo que no se puede abrir, lo salta en vez de pararse (si es uno
  que se eligió a mano, se queda el aviso y no se salta nada).
- **El reproductor ya no se queda en «preparando» para siempre**: si ffmpeg
  no podía preparar un archivo (un `.opus` o un `.m4a` dañado), se volvía a
  intentar sin fin y sin un error. Ahora se dice por qué y, si la lista
  llegó sola a él, sigue con la siguiente. Y lo que esperaba a ffmpeg se
  olvida al pedir otra canción: antes, cuando ffmpeg acababa, la vieja
  entraba sobre la que ya sonaba.
- **Arreglado, en el clic**: un tropiezo pasajero del detector dejaba la
  canción con el clic aproximado (un solo tempo) hasta cerrar DanPlay; ahora
  se vuelve a intentar a los dos minutos, hasta tres veces. Una canción sin
  pulso claro ya no vuelve a pasar la red entera en cada sesión (lo que oyó
  se guarda). Y si el núcleo no contesta, el botón del clic no se queda en
  «Cargando…» para siempre.
- **Arreglado, en el estudio**: con unas notas de más de 4.000 letras no se
  guardaba nada (ni tramos, ni marcadores, ni mezcla); ahora se guardan las
  primeras 4.000 y todo lo demás. Y los marcadores del 51 en adelante
  desaparecían al recargar: se guardan los 200 que se admiten.
- **Más ligera**: preguntarle la versión a yt-dlp ya no deja esperando a la
  lista (más de un segundo al cambiar de vista), y el registro ya no se
  llena con los avisos de cada rareza de cada archivo (eran nueve de cada
  diez líneas, y lo útil se iba antes de leerlo).
- **Las pistas separadas, también en Ogg Vorbis** (Ajustes › Pistas
  separadas): ocupan unas cuatro veces menos que en FLAC, como en Opus,
  pero suenan al momento. Las de Opus había que prepararlas la primera vez
  que se abrían (pasarlas a FLAC en la caché, con su espera, y ocupando
  allí lo que se quería ahorrar). Opus sigue estando, y lo ya guardado en
  Opus suena igual.
- **Arreglado, en el estudio**: la tecla B sin haber marcado A hacía un
  tramo desde 0:00 y mandaba la canción al principio; ahora pide marcar A.
  Cuando el detector de pulso no puede con una canción, el estudio dice que
  el clic es el aproximado y por qué, en vez de callarlo. Y las notas no
  dejan escribir más de lo que se guarda.
- **Una prueba de instalación limpia** (`scripts/test-install.sh`): instala
  el `.deb` en una Debian y una Ubuntu recién hechas y comprueba que no le
  falte nada para abrirse y sonar. Con el paquete de la 1.40.1 falla justo
  donde falló de verdad: no pedía el puente de sonido.
- **En el celular, el clic y la guía de una secuencia ya no suenan con la
  música**: al tocar una secuencia como canción se oían el «Click Track» y
  la «Guide» mezclados con todo (y por el lado de la mesa, con el clic a la
  izquierda). El `.danpista` dice ahora cuáles son, y en los de antes se
  saca de su nombre.
- **El celular abre todos los `.danpista` de la PC**: rechazaba la pista
  entera si una parte se llamaba «Keys (2)», «E.Gtr 1» o «BGV's», o tenía
  un nombre largo con tildes. Ahora los abre, y la PC los escribe además con
  nombres que acepta también un celular sin actualizar. (La PC tampoco abría
  esos suyos; ya sí.)
- **Volver a mandar una pista al celular trae lo que se rehízo en la PC**:
  el estudio del celular tapaba entero al nuevo, y las guías se quedaban
  mudas porque apuntaban a archivos borrados. Ahora lo que no se tocó en el
  celular llega con la pista nueva (la guía, los marcadores, el clic
  propio), lo que sí se tocó se queda, y ninguna guía queda sin su archivo.
- **En el celular**: una canción dañada se dice cuál es y la lista sigue
  (se paraba, o saltaba sin explicar nada); la salida y el reparto elegidos
  valen desde que se abre la app, sin corte al entrar al estudio; importar
  dice «Importando…» y dos importaciones seguidas ya no se pisan; las
  velocidades son las mismas que en la PC; «atrás» cierra el panel de
  Carpetas; ya no se piden carátulas que no existen; y se fue de Ajustes
  el «Fundido entre canciones», que en el celular no hacía nada.
- **Arreglado, en el celular**: transponer un cifrado sin tono escribía
  sostenidos donde la PC escribe bemoles («A# F# G#m» por «Bb Gb Abm»).
- **Los fallos del reproductor se quedan a la vista**: lo que no se pudo
  reproducir salía un instante en la barra y se perdía con el siguiente
  cambio; ahora es un aviso que se queda unos segundos.
- **Avisos de datos mal formados en castellano**: cuando al núcleo le llega
  algo que no vale, el aviso salía en inglés («Field required», «Input
  should be a valid string»…) y la app lo enseñaba como un JSON en bruto.
  Ahora dice qué campo y qué le pasa («provider: falta», «remove: puede
  tener como mucho 200 elementos, y tiene 250»), y si el JSON está roto,
  dónde y por qué («se acaba a medias», «una clave sin comillas»).

## 1.40.1 — 2026-10-24

- **Por dentro, Rust de verdad**: el núcleo ya no copia cómo hacía Python
  cada cosa (sus rutas, su JSON, sus errores, sus tablas de caracteres);
  usa las reglas de Rust, que en Windows y macOS son las del sistema. Unas
  9.000 líneas menos. Lo guardado se sigue leyendo igual (ver
  [docs/historia/MIGRATION.md](docs/historia/MIGRATION.md), «La fase 6»).
- **Mensajes en castellano**: lo que fallaba al leer una respuesta de la IA,
  de yt-dlp o un cifrado salía con el texto de Python en inglés
  («invalid literal for int()…»); ahora dice qué pasó.
- **El asistente** ya no ve «None» donde falta un dato (el artista de lo que
  suena, una búsqueda vacía).
- **Arreglado**: al editar la ficha de una canción sin año, se escribía
  «None» como año en la etiqueta del archivo.
- **Arreglado**: si las pistas mejoradas (o la canción con sus pistas)
  tardaban en estar listas al relevarse sonando, la canción volvía atrás un
  poco y el clic dejaba de cuadrar con los golpes. Ahora siguen desde donde
  iba.
- **Arreglado**: lanzar yt-dlp justo después de ponerlo al día podía fallar
  con «text file busy»; ahora se reintenta.

## 1.40.0 — 2026-10-23

El núcleo, en Rust y dentro de la app: lo que hacía en Python, ahora en
Rust (ver [docs/historia/MIGRATION.md](docs/historia/MIGRATION.md)). Por fuera todo sigue
igual; por dentro va más rápido y gasta menos.

- **Sin Python**: el núcleo va dentro de la propia app. Ya no hay un
  programa aparte que arrancar y vigilar: la app no espera a que se
  levante, gasta menos memoria (un proceso en vez de dos) y no abre ningún
  socket ni puerto, tampoco en Windows. El paquete pesa menos (el `.deb`, de
  166 a 145 MB, y una vez instalado, de 357 a 257 MB) aunque lleva más
  dentro: yt-dlp, su programa oficial, que se pone al día solo desde
  Descargas, y ONNX Runtime, que mueve el clic, separar en pistas y las
  voces de las guías.
- **Arranca más ligera**: la interfaz se carga por partes, mientras se usa:
  al abrir la app, solo lo que se ve (la mitad de código y un 40 % menos
  de estilos); el modo estudio, la ficha, las otras vistas de la lista o
  los ajustes llegan al pasar el ratón por su botón o en un rato libre, y
  ya están cuando se abren. La ventanita del reproductor y la proyección se
  crean la primera vez que se usan: con la app recién abierta son 3
  procesos en vez de 5 y unos 90 MB menos de memoria.
- **El índice en Rust**: la base se abre con SQLite desde Rust, y buscar,
  recorrer las carpetas, escanear, cada canción, las listas, lo abierto
  desde fuera, las conversaciones y el diario van en Rust. Recorrer las
  carpetas, de 1,5 a 4 veces más rápido; leer las etiquetas del escaneo, en
  paralelo.
- **El análisis en Rust**: el clic (Beat This!) y separar en pistas (Demucs
  y el Mega53) corren en ONNX Runtime desde Rust; separar gasta unos 300 MB
  menos de memoria.
- **Y más**: los nombres, la teoría y los cifrados, la conversión, la forma
  de onda, las miniaturas, los duplicados, la guía hablada, la rejilla del
  clic guardada y «Re-analizar el clic», enriquecer una canción (la letra,
  la carátula, la ficha de la IA, su cifrado y rellenar lo que falta) e
  importar lo que hay en Entrada/.
- **Arreglado**: el segundo intento de convertir un archivo (sin la
  carátula) no funcionaba nunca; un tiempo «inf» en un marcador se guardaba
  como algo que la interfaz no podía leer; si algo escribía en la base a la
  vez que un escaneo (el diario, una descarga), podían quedarse sin entrar
  las canciones de esa tanda; y una base borrada con la app abierta volvía
  vacía, sin poder guardar nada, hasta reiniciar. Y lo que destaparon las
  pruebas al pasar a Rust: un error de yt-dlp escrito con color perdía su
  motivo («yt-dlp terminó con el código 1»); el clic de una canción se podía
  calcular dos veces si se pedía justo cuando salía de la cola; y los textos
  que llegan de fuera (títulos de YouTube, páginas) dejaban pasar algunos
  caracteres de formato invisibles.
- **Lo de dentro, en inglés**: carpetas, crates, módulos, funciones y
  variables (lo que se ve sigue en castellano). Lo guardado con nombre en
  castellano se renombra solo al arrancar, sin perder nada: en los datos de
  DanPlay, `pulso/`, `separador/`, `guias/`, `voces/`, `diario.json` y
  `terminos.json` (y si conviven el nombre de antes y el de ahora, se
  juntan, con lo más reciente de cada cosa); en las carpetas de música, `.danplay-pistas.json`,
  `.danplay-ondas.json` y `.danplay/diario.json` (los de antes se siguen
  leyendo); y las preferencias de la interfaz. El `.danpista` del celular no
  cambia.
- **Para quien compila**: Python ya no está en el repositorio. Sus casi
  1.000 pruebas, pasadas a Rust una a una con los mismos valores esperados
  (dónde está cada una, en [docs/historia/TESTS-PORT.md](docs/historia/TESTS-PORT.md)); las de
  la interfaz de extremo a extremo, contra `danplay-server`; los datos que
  viajan con la app, de `danplay/data` a `data/`. Los paquetes, sin
  PyInstaller ni uv; `scripts/data.sh` deja los datos y ONNX Runtime en
  `desktop/src-tauri/data/`, la foto del
  catálogo de modelos la saca la propia app (`--models-snapshot`) y
  `build-windows-cross.sh` ya no lleva el Python embebido ni pide
  `--no-crate`. QuickJS-NG en vez de Deno para los retos de YouTube
  (−93 MB). Las órdenes de los scripts, en inglés:
  `./scripts/github.sh tests|packages|download`, `./scripts/test.sh
  --quick`, `./scripts/dev.sh --sandbox [--clean]`, `build-android.sh
  --emulator`, `tools-macos.sh --with-ffprobe` y `build-windows-cross.sh
  --installer --with-tools`. La interfaz se instala con Bun y se compila,
  se prueba y se formatea con Vite+ (`vp`, con Oxfmt en vez de Prettier).

## 1.30.0 — 2026-10-17

El modo estudio como una secuencia: cada cosa por su lado desde su carril,
la guía automática que anuncia las partes de la canción, exportar en una
ventana clara y un recorrido que lo enseña todo con animaciones.

### Canales, en cada carril

- **L y R en cada carril** (la canción, cada pista, el clic y cada carril de
  guías): la canción por la derecha y las guías por la izquierda, o cualquier
  instrumento a un lado. Con una interfaz de más salidas, un botón por
  salida (1, 2, 3…). **Est / Mono** al lado: por un solo canal va en mono;
  por dos, se elige.
- **El clic tiene su carril** debajo de la onda, con sus golpes, callarlo,
  su volumen y sus canales.
- «Salidas» queda para la salida de audio y los repartos de siempre; cada
  cosa por su sitio se elige en su carril (en el celular, en «Salidas»).
- **«Mezcla» y «Canales»** en la barra de la onda ocultan esos mandos de los
  carriles: más sitio para ver la canción y las guías.

### Guías

- **Guía automática** (✨, junto a «Guía»): DanPlay busca las partes de la
  canción (intro, estrofas, coros, pre coro, puente, solos de guitarra,
  piano o batería, final) y las dice justo antes de cada una, en su carril
  «Partes». Con las pistas separadas sabe dónde canta la voz y quién hace un
  solo. Si ya tienes una voz elegida, la hace sin preguntar; otra vez, la
  rehace.
- **Cambiar la voz** de las guías de un carril (en su «⋯»): se vuelven a
  decir con la voz nueva.

### Exportar

- **Un solo «Exportar…»** que abre una ventana: la canción, la mezcla de las
  pistas o para el celular, y con qué (las guías, el clic, la velocidad y el
  tono, los canales), cada cosa explicada. Lo marcado se recuerda.
- **Con los canales:** el archivo suena como lo oyes, cada cosa por su lado
  (L o R) y en estéreo o en mono, para usarlo como una secuencia.

### Estudio

- **Con la onda bloqueada, «ir con un clic»** (junto al candado): un clic en
  la onda lleva la canción ahí, también sonando, sin quitar el tramo.
- **Un recorrido** por el modo estudio, con animaciones que se mueven solas
  (arrastrar un tramo, poner una guía, mandar cada cosa a su lado): sale la
  primera vez y con «?».
- **Los menús, cortos:** el nombre de cada opción se ve entero, lo largo va
  en un aviso y la opción puesta (el estilo de la onda, «al acabar») va
  marcada en color, en vez de decir «puesto».
- Velocidad y tono, en una columna más estrecha: más sitio para el clic, los
  marcadores y las notas.

## 1.28.3 — 2026-10-17

El celular: su modo estudio a la vista, las guías solo para oírlas, las
salidas a mano y la música del teléfono, también la de la tarjeta SD.

### Arreglos

- **«Se pausa solo»**: con un tramo elegido, «Al acabar» viene en «parar», y
  al final del tramo la canción se para y vuelve a su principio. En el
  teléfono esa opción quedaba tapada y no se veía. Ahora está a la vista y,
  cuando se para así, se dice (también en la PC).
- **En el teléfono, la cabecera del estudio y la barra del tramo se
  aplastaban** y se montaban unas sobre otras.
- **«Salidas» no se podía desplazar**: con varias pistas no se llegaba al
  clic ni a las guías.
- **La música del teléfono no encontraba tus carpetas**: solo miraba la
  memoria interna (sin la tarjeta SD ni las carpetas de Telegram o
  WhatsApp) y salían los tonos del sistema. Ahora lo dice Android.
- Escuchar una guía en el teléfono daba error.

### Celular

- **El tramo, en dos filas:** su tiempo con «Ahora», guardar y quitar; debajo,
  «Al acabar el tramo: repetir · parar · seguir».
- **«Salidas» en la cabecera del estudio**, junto a «⋯» y ocultar: el clic y
  las guías a un lado y la música al otro, como una secuencia, cada cosa en
  estéreo o en mono y en su tarjeta.
- **Las guías vienen de la PC:** en el teléfono se oyen y cada carril se
  calla, se deja solo o cambia de volumen, como las pistas; se hacen y se
  cambian en la PC.
- Los paneles (carpetas, salidas), con su margen.

## 1.28.2 — 2026-10-16

El modo estudio del escritorio, más a mano: los mandos encima de la onda,
iconos con su aviso en vez de textos largos, y las guías con su onda, un
editor, importar audios y el imán a los pulsos.

### Arreglos

- **Escuchar una guía daba un error** en Linux (y no sonaba): la escuchaba
  el WebView, que depende de los complementos de GStreamer. Ahora la escucha
  el motor de audio, por la salida del sistema.

### Estudio

- **Los mandos de la canción encima de la onda:** al principio, 5 s atrás,
  sonar o pausar, detener, 5 s adelante y dónde va, sin bajar al reproductor.
- **Menos texto y más iconos:** la cabecera y la barra de la onda son
  iconos; al dejar el ratón encima un momento sale un aviso con lo que hace
  cada uno. Lo que se hace con el ratón sobre la onda va en su botón de
  ayuda.
- **Más sitio para la onda:** sin pistas separadas, la columna de la
  izquierda se estrecha y la onda se llama «Canción».
- Movimiento y transiciones: los iconos que cambian, las guías que
  aparecen, la tarjeta de la guía y la lista.

### Guías

- **Se llaman «Guías»**: en ellas va cualquier cosa que ayude a tocar la
  canción, no solo frases habladas.
- **Importar un audio corto** del equipo (WAV, MP3, FLAC, OGG, M4A…), que no
  dure más que la canción, como mucho cinco minutos: en el «⋯» de cada carril
  o con el clic derecho sobre él, y en la tarjeta de la guía.
- **Un editor para lo grabado o importado:** su onda, recortar los bordes
  arrastrándolos, fundido de entrada y de salida, quitar el ruido de fondo,
  quitar los graves y golpes del micrófono e igualar el volumen. Se escucha
  con los cambios antes de guardar, y se guarda como una guía nueva (la de
  antes no se toca).
- **Cada guía con su onda** en su carril, y lo que dura de verdad.
- **El imán:** con él puesto, las guías se pegan a los pulsos del clic al
  ponerlas o moverlas (y antes y después van de pulso en pulso). Usa los
  pulsos de la canción, así que sigue sus cambios de tempo.
- **Clic derecho en una guía:** escucharla, editarla, ir a ella, pasarla a
  otro carril o quitarla.
- **En la lista**, en orden: pulsar una lleva a ella en su carril, que
  destella.

## 1.28.1 — 2026-10-16

Arreglos de la 1.28 en Linux, las guías en sus carriles, exportar con o sin
guías, la onda a tu gusto y las salidas más claras.

### Arreglos

- **En el paquete de Linux no se veía la onda ni se podía separar** («ffmpeg
  no pudo leer la canción … CXXABI_1.3.15 not found»): el núcleo empaquetado
  hacía que ffmpeg cargara bibliotecas viejas que lleva dentro. Las ondas y
  el clic que ya estaban hechos se veían; lo nuevo, no.
- Sin onda, se dice por qué (antes, siempre «hace falta ffmpeg»).
- En «Salidas», mandar una pista a su propia salida podía hacerla sonar por
  la principal.
- Una mezcla con más de 8 pistas (la calidad máxima, una secuencia) no se
  podía guardar.

### Todo dentro

- **Los paquetes de Linux traen ffmpeg, fpcalc y Deno**, como ya los de
  Windows y macOS: no hay que instalar nada aparte, y descargar de YouTube
  funciona sin más.

### Guías habladas

- **En sus carriles**, debajo de la onda, como las pistas separadas: hasta
  seis, cada uno con su nombre, callar, solo, volumen y su salida (uno a los
  cascos del baterista y otro a la banda). Con la canción o con sus pistas.
- **Solo con la canción parada** se ponen (doble clic en el carril), se
  mueven (arrastrándolas) y se cambian (pulsándolas).
- **Exportar** la canción tal cual o las pistas como suenan, con las guías o
  sin ellas: en el menú del estudio.

### Estudio

- **Seis estilos para la onda:** barras, bloques, rayitas, suave, contorno y
  con reflejo. En el menú del estudio o con el clic derecho sobre la onda.
- **La rueda, como en un editor de música:** Ctrl + rueda (o pellizcar)
  acerca, Mayús + rueda recorre la canción y la rueda sola baja el panel.
- **Estéreo o mono**, cada cosa en «Salidas» (para una mesa o una sala en
  mono).
- **Solo las salidas que tienes:** en Linux salían unas 35 (complementos de
  ALSA y cada tarjeta con todos sus nombres); ahora, una por salida de
  verdad. Si el sistema tiene ocupada la elegida, suena por la del sistema
  y se avisa.

## 1.28.0 — 2026-10-16

El fuerte de DanPlay, la pista y el metrónomo, rehecho para tocar en directo:
un motor de audio nuevo sin cortes, el clic arreglado (sin silencios ni
saltos), las salidas a la mesa como una secuencia, guías habladas, más
instrumentos separados, abrir secuencias descargadas, listas que no se
rompen aunque muevas la música, y «Acerca de DanPlay» con las novedades, los
términos y los créditos.

### El reproductor y el modo estudio

- **Motor nuevo, sin cortes:** los tramos se repiten a la muestra exacta, el
  clic va pegado a la música a cualquier velocidad, y pasar de la canción a
  sus pistas (o cambiar una pista) entra a la par, sin salto.
- **Varios tramos:** se tocan uno detrás de otro hasta el final, o en bucle.
  «Al acabar: Repetir · Parar · Seguir» funciona (antes se repetían siempre).
  Quitar «varios» deja uno solo.
- **Marcadores:** se eligen uno o varios y se tocan en bucle o una vez.
- **Ocultar el estudio ya no quita nada:** el clic, los tramos, la velocidad
  y el tono siguen sonando. Solo «Salir del modo estudio» vuelve a la canción
  tal cual.
- **El tono en palabras:** «medio tono», «1 tono», «1 tono y medio», «¼ de
  tono».
- **La onda se acerca con la rueda del ratón:** se ven los clics y se ponen
  marcadores y guías donde van.
- **Diseño del estudio** más ordenado, en pestañas cuando no cabe.

### El metrónomo

- **Más fuerte**, y dos sonidos nuevos: claves y charles.
- **El clic propio:** los pulsos se mueven a mano sobre la onda y se guardan
  con la canción. Clic automático, el propio o uno a mano para todas.
- **Sin silencios ni saltos:** el análisis nuevo repara los saltos de fase
  (el clic que se iba a contratiempo unos compases), rellena los huecos donde
  dejaba de sonar y, si la canción se grabó a clic, lo lleva a tempo fijo. Con
  la batería separada, se apoya en ella.
- **«Re-analizar…»:** de toda la canción o solo del tramo elegido: arreglar
  huecos y saltos, tempo fijo, con la batería separada o rellenar silencios.
  Tarda nada: se guarda lo que oyó la red.
- Se pasó el análisis nuevo por toda la biblioteca.

### Las salidas: como una secuencia en directo

- **«Salidas»:** por dónde suena la música, cada pista, el clic y las guías.
  Todo junto; clic y guías a la izquierda y música a la derecha (un cable en
  Y a la mesa y a los cascos); clic y guías por 1-2 y música por 3-4 (una
  interfaz de 4 salidas); o cada cosa a medida, en estéreo o en mono. Se
  cambia en directo, sin cortar. También en el celular.

### Guías habladas

- Un punto de la canción dice «Coro», «Puente, cuatro tiempos», «Sube medio
  tono»: **escrito** y dicho por una voz (diez voces naturales y voces de
  España, México y Argentina, en el equipo y sin internet salvo para bajarlas
  una vez) o **grabado** con tu micrófono. Suena justo ahí, por la salida de
  las guías, a cualquier velocidad.

### Separar en pistas

- Mientras se separa una canción, la siguiente se pone en la cola y lo dice.
- **Más instrumentos (máxima calidad):** la percusión aparte de la batería
  (congas, pandereta…), la voz principal y los coros, guitarra eléctrica y
  acústica, piano, órgano, teclados, cuerdas, metales y vientos, los que
  suenen. Es lenta (unos 15-25 min por canción) y pide unos 5 GB de memoria
  libre; se baja su separador la primera vez (1,4 GB).
- «Llevar al celular» se llama ahora **«Convertir a DanPista»**.

### Secuencias descargadas

- **«Abrir secuencia»:** la carpeta de una secuencia (MultiTracks, Loop
  Community: sus pistas, el «Click Track», la «Guide» y el proyecto de
  Ableton) queda lista para tocar: la canción en «Secuencias», sus pistas en
  el estudio (el clic y la guía a la salida del clic), sus partes como
  marcadores y el clic exacto del proyecto. Abrir con DanPlay una de sus
  pistas también la ofrece.

### Tu música, donde esté

- **Mover la carpeta de música o volver a bajar una canción ya no pierde lo
  hecho:** se reconoce la misma canción (aunque sea otro archivo) y recupera
  sus pistas separadas, su clic, sus marcadores y sus listas, corrigiendo lo
  que traiga de más o de menos la descarga nueva. Lo que ya se había perdido
  se recupera solo al abrir la app.
- **Abrir un archivo pone detrás los de su carpeta**, como cualquier
  reproductor.

### Las listas ya no se rompen

- **Un diario junto a tu música:** tus listas (en su orden, con su nota y su
  color), las estrellas, las favoritas, lo del modo estudio y los cifrados se
  guardan también en `.danplay/diario.json`, dentro de tu carpeta de música,
  unos segundos después de cada cambio. Si mueves la música a otro disco,
  renombras carpetas o canciones, o la base de DanPlay se pierde, al abrir se
  compara con lo que hay y todo vuelve a su sitio. Las listas exportadas
  (`Listas/*.m3u8`) se reescriben con las rutas nuevas.
- **Una canción que desaparece sigue en su lista** como «No está», en su
  sitio y con su nombre: su menú la busca en tu biblioteca, la busca para
  bajarla otra vez o la quita. Si vuelve (con otro nombre o en otra carpeta),
  la lista la recupera sola. La barra lateral dice cuántas faltan en cada
  lista.
- **Al mandar una canción a la papelera desde DanPlay**, se pregunta si sale
  también de sus listas (marcado por defecto): así no se queda como «No
  está» si de verdad la querías fuera.
- Al abrir, un aviso dice lo que se recuperó.

### Acerca de DanPlay

- **Novedades:** lo de cada versión, corto. Tras una actualización, la barra
  lateral dice «Nuevo» y un aviso lo cuenta al abrir.
- **Términos y condiciones:** salen la primera vez que se abre DanPlay; para
  aceptarlos hay que leerlos hasta el final y marcar la casilla. Sin
  aceptarlos se puede escuchar y ordenar la música, pero no separar en
  pistas, usar el asistente de IA ni «Transformar»: al intentarlo, salen.
- **Créditos:** DanPlay es obra de Daniel Rangel, y se dice en la página,
  en la bienvenida y al pie de la barra lateral, con su Telegram
  ([@Dani17r](https://t.me/Dani17r)) para quien quiera colaborar.

### En el celular

- **Música del teléfono:** cualquier canción del teléfono (MP3, M4A, FLAC…),
  no solo las pistas traídas, eligiendo las carpetas como en la PC. Al poner
  una, siguen las de su carpeta. Con su modo estudio y su clic.
- **El volumen de la app**, a mano y a la vista en el reproductor.
- Las salidas y las guías habladas, como en la PC.
- «Acerca de DanPlay» en el menú: los créditos, las novedades y los términos.

## 1.27.0 — 2026-10-14

La app del celular se rehace para los dedos: todo un poco más grande y con
más aire, un menú de lado con tus listas y los ajustes, un reproductor nuevo,
el modo estudio a la medida de la pantalla y los mandos en la bandeja de
Android. Y se llama como la de la PC: **DanPlay**. Solo cambia el celular.

### En el celular

- **Poner una canción:** doble toque en ella. Con un toque se elige y abre
  debajo sus botones grandes (Reproducir, Estudiar, Letra); la carátula
  también la pone, y mantenerla pulsada (o su ⋮) da el resto de opciones. En
  Ajustes se puede hacer que un toque baste.
- **El reproductor:** abajo, una barra baja con la carátula, el título, sonar
  y la siguiente. Tocándola se abre entero: la carátula grande, la barra de
  tiempo para el dedo, saltos de 10 s, aleatorio, repetir, y el estudio, la
  letra y la cola a mano. Se cierra con la flecha, con «atrás» o bajándolo.
- **El modo estudio, más fácil:** desliza hacia arriba la barra del
  reproductor y se abre; bájalo por su cabecera y se cierra. Ocupa toda la
  pantalla, con la onda a todo lo ancho y el nombre de cada instrumento sobre
  su carril, y debajo cada pista con M, S y su volumen, grandes. «Varios
  tramos» y el candado van encima de la onda, no sobre ella: ya no tapan el
  final de la canción. Con el estudio abierto, la barra de abajo lleva la
  hora, la barra de tiempo y los saltos de 10 s.
- **El menú de lado (☰):** Mis pistas, Favoritas, **tus listas** (la del
  domingo, la del ensayo: se crean, se ordenan subiendo y bajando canciones y
  se tocan en orden o al azar), Importar, Ajustes y cómo traer pistas de la
  PC.
- **Los mandos en la bandeja de Android y en la pantalla de bloqueo:** pausa,
  anterior, siguiente y la barra de tiempo, con la portada. Funcionan con la
  app en segundo plano, y también los botones de los auriculares.
- **Ajustes** con botones grandes: el tamaño de la letra, el tema, filas más
  bajas, el fundido entre canciones y si la pantalla se queda encendida.
- **Letra y acordes** a pantalla completa y con letra de leer.
- **Los nombres largos** se cortan con cuidado (dos líneas en el reproductor
  y en la ficha, una en las listas) y nada queda pegado; probado también en
  teléfonos de 360 px.
- Fuera el recuadro azul que Android pintaba al tocar los botones: ahora cada
  botón responde con un pequeño hundimiento, y las transiciones son solo de
  movimiento, fluidas en cualquier teléfono.
- **Al instalarla:** sale el logo de DanPlay (antes, el de Tauri), la versión
  de verdad (antes decía 1.0) y va firmada con las tres firmas de Android
  (v1, v2 y v3). La pantalla de arranque ya no da un fogonazo blanco.
- El APK se llama ahora `DanPlay-X.Y.Z-android.apk`. Se instala encima de la
  1.26 sin perder las pistas.

## 1.26.0 — 2026-10-14

Lo que separas en la PC se estudia ahora en el celular: una app nueva para
Android, **DanPlay Pistas**, con la misma cara que DanPlay y nada de
convertir ni ordenar. Solo importa las canciones ya separadas y las deja
estudiar, para ti y para tu banda.

### En el celular

- **Cada parte con su volumen:** callar la batería para tocar encima, dejar
  sola la voz para aprenderla, subir el bajo. Las mismas M y S que en la PC.
- **El clic en el pulso de la canción**, el que calculó la PC, con su «1»,
  su compás y la cuenta para entrar. También a menos velocidad y en la vuelta
  de un tramo.
- **Velocidad sin cambiar el tono y tono sin cambiar la velocidad**, los
  **tramos** que se repiten, la **letra** y los **acordes** (también en otro
  tono).
- **Lo que dejaste puesto en el estudio de la PC viaja con la canción**: la
  mezcla, los tramos, los marcadores. Lo que cambies en el teléfono se queda
  en el teléfono.
- **Abrir con DanPlay Pistas:** toca el archivo en WhatsApp, Descargas o
  Drive y se importa solo; o desde la app, con «Importar» (varios a la vez).
- Mientras suena, la pantalla no se apaga; y con «atrás» la app pasa a
  segundo plano sin cortar la música.
- El APK está en `dist/installers/` (Android 8 o más nuevo). La de iPhone
  queda preparada: falta compilarla en un Mac y firmarla con Apple.

### En la PC

- **Llevar al celular**, en el menú de las pistas de una canción (el «⋯» del
  estudio y el clic derecho; con varias elegidas, todas): un archivo
  `.danpista` por canción en `Celular/`, junto a `Separadas/`, de 20 a 50 MB.
  La carpeta se abre sola para arrastrarlo a WhatsApp o al teléfono.
- El modo estudio en una ventana estrecha (700 px o menos) ya no monta las
  secciones unas encima de otras.

## 1.25.0 — 2026-10-11

El clic ya no se hace esperar a ciegas y sigue a cada canción, pasar de la
canción a sus pistas no se nota, las canciones se funden al pasar de una a
otra, «Transformar» ordena tu carpeta canción por canción, el estudio puede
ocupar todo el alto y todo se mueve con suavidad.

### Clic

- **«Clic automático».** Cada canción trae su clic y sus ajustes, también al
  pasar de una a otra y con el estudio cerrado (antes, con el estudio
  cerrado, seguía el de la anterior, suelto). La primera vez de cada canción
  tarda unos segundos: mientras tanto el clic no suena (si venía sonando, se
  calla), su botón no deja ponerlo y la onda se va encendiendo con lo que
  lleva; al llegar, vuelve solo. Con el clic puesto, las siguientes de la
  cola se preparan por adelantado.
- **Sin él, a mano:** el tempo que pongas sigue igual en todas las
  canciones, sin esperar a nada.
- **Lo calculado ya no se pierde.** Al guardar algo del estudio en la
  canción se perdía su clic y había que volver a calcularlo (15-20 s); en tu
  biblioteca, 11 de los 19 guardados ya no valían. Ahora se conserva, también
  al mover la canción.

### Reproductor

- **De la canción a sus pistas sin corte**, y al revés, y al cambiar la
  velocidad o el tono: la nueva entra a la par justo donde iba la otra.
- **Fundido entre canciones:** la que se va baja mientras sube la siguiente.
  Se elige en Ajustes › Reproducción (de 0 a 12 s; de fábrica, 4). Al cambiar
  tú de canción, como mucho 2 s; con el clic o tramos puestos, sin fundido.
- Si se mueve la canción que suena, sigue sonando y lo que la vuelve a abrir
  (un salto, las pistas, otra velocidad) la abre de su sitio nuevo.

### Transformar

- Un botón **«Transformar»** en la barra de arriba pone cada canción en su
  sitio y con su nombre (`Artistas/Artista/Artista - Título`), **una a una**:
  dónde está, dónde iría y por qué. Se aplica, se corrige el artista o el
  título antes, se salta o se deshace; «Aplicar las seguras» hace las
  seguras seguidas. «¿Qué hace?» lo explica.
- Es la misma canción (estrellas, listas, estudio, pistas y clic van con
  ella) y, si está sonando, sigue sonando. Tus carpetas propias (Pistas,
  Tutoriales…) no se tocan, y lo que solo dicen las etiquetas se propone para
  revisar: en una biblioteca de verdad, fiarse de ellas dejaba peor muchos
  nombres.

### Estudio e interfaz

- **«Grande»**: el estudio a todo el alto, sin tapar el reproductor; si lo
  cierras grande, se vuelve a abrir grande.
- **Movimiento** en ventanas, menús, botones, campos, el interruptor, las
  pestañas y al cambiar de página, corto y suave (y nada si el sistema pide
  movimiento reducido).

## 1.24.1 — 2026-10-11

Dos arreglos del asistente, y los paquetes de Mac, también para Intel.

### Arreglos

- **La tabla de la lista ya no dice «falta» de lo que acaba de entrar.** Al
  terminar la descarga, cada canción que entró en la lista aparece en su
  fila como «bajada, en la lista», también al volver a abrir la
  conversación.
- **Cuando YouTube frena, se deja de preguntar.** Al primer «demasiadas
  peticiones» o «no eres un robot», las demás búsquedas de la tarjeta se
  paran en vez de insistir.

### Para quien desarrolla

- El paquete de Mac Intel lleva onnxruntime 1.23.2, la última versión que
  existe para ese procesador (los tres modelos cargan con ella).
- `scripts/build-macos.sh` lanza la compilación de Mac y deja los `.dmg` en
  `dist/installers/`. El portátil de Windows también sale ahí, con la
  versión en el nombre: todos los instaladores en una sola carpeta.
- Las pruebas con tope de tiempo se ajustan a la velocidad de la máquina, y
  la del socket usa una ruta corta (en macOS se pasaba del límite).

## 1.24.0 — 2026-10-10

El asistente mira primero tu biblioteca y entiende la lista del domingo tal
como llega por WhatsApp; elegir varias canciones a la vez tiene botón,
casillas y barra; y el reproductor ya no se corta cuando el disco está
ocupado.

### Asistente

- **Entiende la lista de WhatsApp.** Pégala tal cual (negritas, emojis,
  @menciones, «Voz», enlaces de YouTube) y la app la lee por su cuenta: las
  @menciones son quien canta o toca, nunca el artista, y el orden numerado
  manda. «Banda:» o «Ensayo:» no se toman por canciones (y te lo dice).
- **Biblioteca primero, siempre.** Cada canción se busca en tu biblioteca
  antes de pensar en YouTube, sin tildes ni mayúsculas, con erratas y aunque
  le sobre el nombre de quien la canta. Si la tienes en varias versiones, usa
  la que ya está en tus listas. Pedir bajar algo que ya tienes no pide
  permiso: te dice dónde está.
- **Arma la lista con lo que hay mientras te pide permiso para lo demás.** Lo
  que tienes entra al momento, en el orden de tu lista; lo que falta aparece
  en una **tarjeta** bajo la respuesta, con lo que encontró en YouTube (se va
  rellenando sola), casillas y «Descargar». Al terminar, cada canción entra
  en su sitio de la lista, sin que tengas que pedirlo otra vez. Nada se queda
  esperando: puedes seguir escribiendo.
- **Más rápido.** Meter la lista del domingo es una sola llamada al modelo y
  1–2 segundos (con tu conversación real: antes, unas 6 llamadas y 20 s, y a
  veces «Me he enredado»). El primer mensaje tras abrir la app ya no espera
  a cargar la IA.
- **Hace lo que pides, y nada más.** «Verifica» compara y no cambia nada;
  dejar la lista exacta (quitando lo que sobra) solo si lo dices; una lista
  nueva solo si la pides. La tabla de la lista trae «Dejar solo estas»,
  «Ordenar como mi lista» y «Deshacer».
- **Un «sí» o un «no»** escrito contesta la tarjeta, como el botón.
- **Escribir.** La caja es de varias líneas (Shift+Enter baja de línea, pegar
  conserva las líneas), tus mensajes se ven con su formato (negritas, listas)
  y lo que escribes mientras responde queda en cola.
- **Quién contesta, a la vista.** Si la IA que elegiste falla (sin saldo,
  clave rechazada, saturada), una franja lo dice y quién contesta en su lugar,
  con «Reintentar con el principal» y «Usar el respaldo como principal» (que
  pregunta antes de cambiar nada). Una IA sin saldo ya no gasta una llamada
  fallida en cada mensaje.
- Una insignia en «Asistente» cuando una propuesta espera tu respuesta y
  estás en otra página.

### Elegir varias canciones

- **Botón «Seleccionar»**: casillas en cada canción, en todas las vistas (y
  la de «todas» en la cabecera de la tabla).
- **Barra** con cuántas son y qué hacer con ellas: añadir a una lista,
  favoritas, Telegram, quitar de la lista, papelera y el menú completo.
- **Ctrl+A** elige todas, **Supr** quita de la lista (en un repertorio) o
  manda a la papelera (con confirmación), y **Escape** suelta la selección.
- **Arrastrar varias** a la vez a un repertorio, o reordenar un bloque dentro
  de uno.
- **En el buscador** también: «Seleccionar» en el desplegable, Ctrl/Mayús +
  clic y Ctrl+Espacio desde la caja; añadir a una lista sin que se cierre.

### Buscar

- La búsqueda trata los nombres sin tildes ni símbolos y en minúsculas, y la
  ñ se respeta.
- Cada resultado del desplegable tiene sus opciones (clic derecho o «⋯»):
  añadir a una lista, favorita, letra, papelera… y el desplegable sigue
  abierto para hacer varias cosas seguidas.

### Reproductor

- **Ya no se corta cuando el disco está ocupado.** La canción se lee a
  memoria por delante mientras suena: separar pistas, analizar, descargar o
  escribir etiquetas a la vez ya no la interrumpe (medido: de cortes de hasta
  1,4 s a ninguno).
- Con velocidad, tono o pistas separadas, más colchón (8 s), y si ffmpeg se
  retrasa, la aguja y el clic esperan en vez de adelantarse.

### Arreglos

- Las listas ya no se pisan cuando se tocan a la vez (el asistente, una
  descarga y un arrastre): sin posiciones repetidas ni canciones perdidas.
- Una descarga que falla dice por qué (YouTube pide verificar, demasiadas
  peticiones, sin red). Un enlace compartido desde un mix ya no consulta la
  lista entera.
- En WebKit (la app en Linux) no se veían la raya de dónde cae una canción
  arrastrada ni la marca de la fila elegida en la tabla.
- La cabecera de un grupo en la tabla agrupada ya no deja columnas fantasma;
  las estrellas de la lista fina se esconden en ventanas estrechas.
- Un Enter pulsado fuera de un campo ya no acepta el diálogo que se abre.
- El título de una conversación sale sin el formato de lo pegado.

### Para quien desarrolla

- `macos.yml`: el paquete de macOS (Apple Silicon e Intel) desde la
  integración continua, sin firma de Apple.
- El banco del asistente con un modelo de verdad vuelve a funcionar y tiene
  los casos de la lista del domingo; las pruebas tienen además un servidor
  OpenAI de mentira para el chat con el SDK real.

## 1.23.0 — 2026-10-07

La ventana se adapta a cualquier tamaño, y el reproductor tiene formas:
pantalla completa, media pantalla, columna, cuadrito y barra.

### Ventana

- **Cualquier tamaño.** La ventana ya se puede hacer pequeña de verdad, y
  cada tamaño tiene su diseño en vez de apretar el de siempre. En estrecho la
  barra de abajo se pisaba (la hora encima del título, la aguja cruzando los
  botones) y en mediano la aguja se quedaba sin sitio y los botones de la
  derecha se salían: ahora la aguja va arriba a todo lo ancho y, cuando no
  cabe todo, lo que falta está en **⋯**.
- **Estrecho, como en el móvil**: la canción a todo lo ancho, la aguja y
  los mandos debajo. En la lista, el artista va en la línea del título, en
  gris.
- **Formas de la ventana**, en Vista, en el botón de la barra o en ⋯:
  normal, pantalla completa (**F11**), maximizada, media pantalla izquierda
  o derecha, **columna** (estrecha y alta, a la derecha), **cuadrito**
  (la carátula y los mandos en una esquina) y **barra** (el reproductor en
  una tira abajo). El cuadrito y la barra van sin marco y siempre encima, y
  se arrastran desde el propio reproductor. **Siempre encima** se puede
  poner en cualquier forma. «Normal» la deja como estaba.
- Lo largo (títulos, artistas, repertorios) se corta con «…» y se lee
  entero al pasar por encima. Con la ventana baja, el menú de la izquierda
  se desplaza entero: los repertorios ya no se montan encima de «Gestión».

## 1.22.0 — 2026-10-07

El metrónomo, revisado canción por canción sobre una biblioteca de verdad:
ya no se acelera a ratos, no mete golpes donde no van, el «1» cae donde
toca y el clic está más sentado.

### Metrónomo

- **Un solo pulso de principio a fin.** La red que saca el pulso lo oía, a
  tramos, al doble (el «y» de cada tiempo) o a la mitad, y el clic iba a 68
  y de pronto a 136 dentro de la misma canción; con ×2 encima, esos tramos
  iban a cuatro veces el tempo. Ahora se elige el pulso que se mantiene
  estable, y los golpes sueltos de más o de menos desaparecen.
- **El «1» donde toca.** Los compases salían de 1, 2, 5 u 8 tiempos cuando
  la red no oía un «1»; ahora el compás se mantiene, y solo cambia (el 2/4
  antes del coro) si la canción lo marca de verdad. El acento vuelve a
  servir.
- **Más preciso.** Cada clic caía hasta 10 ms antes o después de su sitio (la
  red mira cada 20 ms); ahora, a 1–2 ms.
- **Sin clic donde no hay pulso**: una intro libre, un final en vivo sin
  tempo o un acorde que se apaga ya no llevan clics a trompicones. Un trozo a
  tempo en el que la banda calla sigue con clic.
- **A otra velocidad, a tiempo.** Despacio (y con el tono corrido), el clic
  llegaba tarde: unos 20 ms a 0,5×. Corregido.
- Las rejillas guardadas se vuelven a calcular solas la próxima vez.
- `scripts/check-metronome.py` pasa por toda tu biblioteca y dice, canción
  por canción, qué hace mal la red y cómo queda el clic.

## 1.21.0 — 2026-10-07

Los acordes y el tono salen de cifrados publicados por músicos, con su
enlace, y no de la memoria de la IA. Si no se encuentran, se dice.

### Acordes

- **Buscar acordes**, en la ficha de la canción: se buscan a la vez en
  Ultimate Guitar y en LaCuerda, cada una con su propio buscador (sin claves,
  y sin buscadores generales, que cortan si se les pregunta seguido). Tarda
  unos 5 segundos y no necesita IA.
- **Leídos tal cual.** Los acordes son los que la página marca como acordes,
  por partes (intro, verso, coro…). Con **Cifrado entero** se ven sobre la
  letra. Siempre se dice de dónde salen («De Ultimate Guitar: … · 157
  votos»), y un clic abre la página para comprobarlo.
- **El tono, solo si el cifrado lo dice.** Si no lo dice, pone «El cifrado
  no dice el tono» y se puede subir o bajar por semitonos. Con tono, se
  transpone a otro como antes. Entre varias versiones de la misma canción
  gana la que dice su tono y han votado otros.
- **Si no está, no se inventa.** «No hay cifrado de esta canción en Ultimate
  Guitar ni LaCuerda», y **Buscar otra vez** cuando quieras. Las versiones de
  otros, las drum cams y los popurrís no se buscan: no se sabe de quién es la
  original.
- Medido en 80 canciones de una biblioteca de alabanza: encuentra 58 (72 %;
  82 % sin versiones ni popurrís), todas la canción correcta, y 28 traen su
  tono. `scripts/evaluate-chords.py` lo mide sobre la tuya.

### Asistente e IA

- La IA **ya no da tono ni acordes**: antes los decía de memoria, como
  aproximación. «Ver detalles IA» queda para el álbum, los artistas y el
  contexto.
- El asistente tiene `get_chords`: busca el cifrado, da la fuente y el enlace,
  y si no lo encuentra tiene dicho que no los saque de memoria.
- **Rellenar información** pone el tono desde el cifrado, solo si lo dice y se
  toca sin cejilla (con cejilla, lo escrito no es lo que suena). Eso ya no
  necesita IA.
- La hoja para el atril lleva los acordes del cifrado por partes, y de dónde
  salen.

## 1.20.3 — 2026-10-07

Mantenimiento: las dependencias al día y las pruebas en verde otra vez. No
cambia nada de lo que ves.

### Por dentro

- **Tauri 2.12** y sus plugins (diálogos, notificaciones, bandeja, registro).
  La interfaz y la parte de Rust van en la misma versión, como pide Tauri, y
  Rust necesita como mínimo la 1.90.
- **Python**: el SDK de OpenAI 3.26, platformdirs, python-dotenv y
  charset-normalizer al día. FastAPI se queda en la 0.141: la 0.142 solo
  añade OpenTelemetry, que una app local no usa, y necesitó dos arreglos
  seguidos.
- **Interfaz**: vite, vitest, eslint, stylelint, vue-tsc y jsdom al día, y
  `source-map-js` 1.2.2 por un aviso de seguridad.
- **Pruebas y CI**: la CI fallaba desde la 1.20.1 por dos pruebas mal
  tipadas y por una regla nueva de Rust 1.99. Además, la prueba de las
  consolas de Windows daba por hecho que corría en Linux. Dependabot vuelve a
  proponer las actualizaciones de Rust, ya no propone TypeScript 7 (vue-tsc
  todavía no lo admite), y la auditoría de npm mira lo que va dentro de la
  app.

## 1.20.2 — 2026-10-03

En Windows ya no se abren ventanas negras al separar pistas, descargar o
analizar canciones.

### Windows

- **Sin ventanas negras.** Cada vez que DanPlay usaba ffmpeg, fpcalc o
  yt-dlp por debajo (separar pistas, sacar la onda, convertir, buscar el
  pulso, descargar), Windows abría una consola negra para ese proceso, y al
  separar una canción salían varias a la vez. Ahora todos los procesos que
  lanza el núcleo van sin ventana.
- En la versión hecha con el Python embebido, también había una consola
  negra detrás de la app mientras estaba abierta: ya no.

## 1.20.1 — 2026-10-03

Al elegir el modelo de IA solo salen los que tu clave puede usar de verdad.

### Asistente e IA

- **Solo los modelos que funcionan con tu clave.** Lo que lista el proveedor
  no es lo que tu clave puede usar: Google enseña unos sesenta modelos a una
  clave gratuita y muchos dan error (retirados para claves nuevas, sin cuota
  en el nivel gratuito, o que no son de chat). Ahora se prueba cada modelo
  con una petición de un token y solo salen los que contestan. Los ocultos
  se cuentan en la nota de la lista, y si tenías elegido uno de ellos, el
  selector avisa de por qué no sirve. Lo probado se recuerda un día, así que
  abrir el modal no gasta cuota; «Cargar la lista» vuelve a probarlos.
- Ya no salen modelos de voz, imagen, vídeo, embeddings o «live» de Google.
- Lo recomendado se elige entre los modelos que funcionan, no del catálogo.
- No se prueban modelo a modelo los servidores locales (Ollama: lo que lista
  es lo descargado) ni las plataformas con cientos de modelos (OpenRouter,
  DeepInfra).

## 1.20.0 — 2026-09-26

La primera vez que descargas algo, DanPlay te pregunta dónde guardarlo, y
a partir de ahí todo lo que bajes va a esa carpeta.

### Descargas

- **¿Dónde guardo lo que descargues?** Antes de la primera descarga, desde
  Descargas o desde el asistente, se pregunta la carpeta, y propone tu
  carpeta de música. Dentro van Artistas, Pistas, Secuencias, Tutoriales y
  Play Along y Entrada: se usan las que ya haya y se crean las que falten.
  Si no era de tus carpetas de música, se añade, para que lo que bajes salga
  en la app. No se vuelve a preguntar: la carpeta se ve (y se cambia) en
  Descargas y en Ajustes → Carpeta de descargas.
- Antes, sin haberla elegido, lo descargado iba a una carpeta supuesta (la
  de Música del sistema) que podía estar en otro disco y fuera de tu
  biblioteca: se bajaba y no aparecía en ningún sitio. Si la carpeta de
  descargas ya no está (un disco sin conectar), se vuelve a preguntar.

## 1.19.0 — 2026-09-26

Lo que bajas de YouTube y no es la canción sin más —una Drum Cam, un
tutorial, una secuencia— se ofrece llevarlo a su carpeta.

### Descargas

- **¿A su carpeta?** Si el título de YouTube dice que es una Drum Cam o una
  pista sin batería, un tutorial, un drum cover o un play along, o una
  secuencia (multitrack, playback, «PB»), al terminar Descargas pregunta
  «Parece una Drum Cam: ¿moverla a Pistas?». Con un clic va a Pistas, a
  Tutoriales y Play Along o a Secuencias, y sigue siendo la misma canción:
  sus estrellas, sus listas, su estudio y sus pistas separadas van con ella.
  Si no, se queda en Artistas, como hasta ahora. Solo pregunta cuando el
  título no deja duda: en una biblioteca real acertó el 97,9 % sin señalar
  ni una canción normal.

### Por dentro

- **Laya, medido y descartado.** Se probó Laya, un modelo que contesta
  preguntas cerradas en tu equipo, en cuatro de los juicios pequeños de la
  app: si el asistente dice haber hecho algo sin hacerlo, el tipo de vídeo,
  el «sí» a una oferta y las órdenes escondidas en letras y páginas. Sin
  afinar no mejora nada de lo que ya funciona, y pesaría 680 MB: no entra.
  El script que lo mide queda en `scripts/evaluate-laya.py`.

## 1.18.0 — 2026-09-26

El metrónomo del modo estudio, para tocar encima: acierta el «1» casi el
doble de veces, cuenta antes de que entre la canción, tiene cuatro sonidos
y va en la mezcla que te llevas.

### Metrónomo

- **El pulso y el «1» los saca Beat This!**, una red que los oye como un
  músico (de la Universidad de Linz, MIT), en tu equipo y sin internet: viaja
  con la app. Medido en GTZAN (diez estilos anotados a mano), el «1» acierta
  0,72 frente a 0,39 del análisis de antes, y en pop y rock 0,88 frente a
  0,56. Y sigue los compases irregulares (el 2/4 antes del coro). La primera
  vez que abres una canción tarda unos segundos; luego es al momento. Si
  algo falla, sigue el análisis de siempre.
- **La cuenta**: uno o dos compases de clic antes de que entre la canción al
  darle a play (en el modo estudio, con la canción en pausa), al tempo y en
  el compás de la canción. Entra justo en su pulso, aunque la pararas a
  mitad de compás. Pausa en plena cuenta la deja en pausa.
- **Cuatro sonidos** de clic: clásico, madera, baqueta (corto, se cuela
  entre los platos) y cencerro (se oye con la banda a tope). Se recuerdan,
  como la cuenta.
- **El clic en la mezcla que guardas**: «Guardarla como suena…» lleva el
  clic si está puesto, con su sonido y su volumen, a la velocidad y en el
  compás que se oyen. Para ensayar con el móvil como en el estudio.

### Por dentro

- `scripts/evaluate-pulse.py` mide cada detector de pulso sobre GTZAN, y
  `scripts/export-pulse.py` regenera el de la app (comprueba que da los
  mismos pulsos que el original).

## 1.17.0 — 2026-09-26

Separar en pistas con la mejor calidad que se ha medido, y con un solo
botón: solo salen los instrumentos que tiene la canción, y juntos suenan
exactamente como ella.

### Pistas separadas

- **Un solo botón, «Separar pistas»**, en el modo estudio y en los menús:
  ya no se elige entre seis o cuatro pistas ni en Ajustes. Sale siempre la
  mejor combinación de separadores, medida (ver abajo).
- **En dos pasadas.** En unos minutos ya tienes las pistas y puedes usarlas
  (unos tres para una canción de cuatro y media); luego la batería y
  el bajo se vuelven a sacar, cada uno con un separador especializado en
  él, y se cambian solos sin cortar lo que suena. El bajo sale más de un dB
  más limpio, y la batería un tercio de dB.
- **Solo lo que está**: una canción sin piano (o sin voz, como una pista de
  acompañamiento) no trae esa pista; lo poco que la red le atribuía va a
  «Otros».
- **«Otros» es lo que queda de la canción**, así que todas juntas suenan
  exactamente como ella: callar la batería deja lo demás entero (más de un
  dB mejor que antes, medido).
- **Un repertorio entero**, desde su menú: «Separar las pistas del
  repertorio» (sin repetir las que ya tienen las mejores). En la cola van
  primero las pasadas rápidas de todas y luego las mejoras, para poder
  ensayarlo cuanto antes.
- **Las separadas con 1.16.0** siguen sonando igual; su menú ofrece
  «Separar otra vez con la mejor calidad». Las que se quedaron sin mejorar
  (la app se cerró a mitad) solo se mejoran.
- **En Opus**, si lo eliges en Ajustes: cuatro veces menos que en FLAC.
- La primera vez se baja más: 223 MB (la red rápida y los dos
  especialistas, de su autor y comprobados). Ajustes lo enseña como un solo
  separador, que se puede borrar.

### Por dentro

- `scripts/evaluate-separator.py` mide cada combinación de separadores con
  las muestras de MUSDB18 (lo que se parece cada pista a la de verdad, y lo
  que tarda); de ahí salen las decisiones de arriba. Cuantizar las redes a 8
  bits se midió y no compensa.
- El reproductor reabre las pistas cuando se rehacen con los mismos nombres
  (al mejorarlas o al separar otra vez), donde iban.

## 1.16.0 — 2026-09-26

Separar una canción en pistas —batería, voces, bajo, guitarra, piano y el
resto— y oírlas en el modo estudio, cada una con su volumen: callar la
batería para tocarla tú, dejar solo el bajo, subir la voz.

### Pistas separadas

- **Separar en pistas**, desde el modo estudio o desde el menú de una
  canción (o de varias elegidas, que van a una cola). Lo hace Demucs, el
  separador de Meta, en tu equipo: sin subir nada ni límites. Seis pistas
  (batería, voces, bajo, guitarra, piano y el resto) o cuatro, algo más
  limpias, sin guitarra ni piano. La primera vez se baja el separador (55 u
  84 MB, del repositorio de su autor, comprobado); luego no hace falta
  internet. Tarda en torno a lo que dura la canción, en segundo plano y con
  poca prioridad, así que se sigue usando la app (y la música no se corta).
- **El mezclador**: con las pistas sonando, la onda del estudio es un carril
  por instrumento, cada uno con su onda. **M** calla una pista, **S** la deja
  sola (o varias a la vez), y cada una tiene su volumen (hasta el doble) y
  su panorama. Los cambios se oyen al momento y sin clics. El bucle, la
  velocidad, el tono y el metrónomo van igual que con la canción, y las
  pistas nunca se desfasan entre sí. Lo que se deja puesto se guarda con la
  canción y vuelve al abrirla.
- **Guardar la mezcla** en mp3, flac o wav: la canción sin batería (o solo
  con la voz y el bajo) para practicar fuera, tal cual o como suena, a otra
  velocidad y tono. Si la guardas dentro de tu biblioteca, entra como una
  canción más.
- **Dónde quedan**: en `Separadas/<canción>/` dentro de tu biblioteca, en
  FLAC (`Bateria.flac`, `Voces.flac`…), archivos que abre cualquier
  programa. No aparecen como canciones sueltas, un escaneo las vuelve a unir
  con su canción si el índice se pierde, y se van a la papelera con ella.
- **Ajustes** dice qué separadores hay bajados y deja borrarlos.

## 1.15.0 — 2026-09-25

El metrónomo, a tiempo en las canciones con síncopa; en el modo estudio,
varios tramos seguidos y opciones para cada uno; y copiar el nombre de una
canción desde cualquier lista.

### Modo estudio

- **Varios tramos que se repiten seguidos**: con «varios» (junto al candado
  de la onda) cada arrastre añade un tramo, y al acabar uno la canción salta
  al siguiente, y del último al primero, saltándose lo de en medio. Un clic
  sobre un tramo lo quita. Se guardan con la canción y, como marcador, van
  juntos: un solo marcador que los vuelve a poner todos.
- **Opciones del tramo**, en su botón ⋯ o con el clic derecho en la onda:
  reproducir ahora, **repetir cuando acabe la canción** (sigue hasta el
  final y entonces vuelve al tramo), ir aquí, ajustar los bordes a los
  pulsos del metrónomo, guardar como marcador, añadir más tramos y quitar
  ese tramo o todos. «Ahora» y «Al acabar» también están junto al tramo.
- **Un clic en la onda quita la selección**; sin candado, o en pausa, además
  lleva la canción a ese punto.

### Listas

- **Copiar el nombre** en las cuatro vistas (tabla, lista fina, fichas y
  cuadrícula): el icono junto al título copia el título, y «nombre», al
  final, el nombre completo como el del archivo pero sin el `.mp3` («Barak -
  Mi Gozo»), para buscarla fuera. Un aviso dice qué se copió.

### Corregido

- **El metrónomo a contratiempo** en canciones con la síncopa 3+3+2 tan
  marcada de mucha alabanza en directo: el análisis tomaba por pulso el golpe
  cada tres corcheas, y en una canción a 138 el clic iba a 92, la mitad del
  tiempo fuera. Ahora reconoce ese patrón y se queda con el pulso de verdad.
  Es un control estrecho: el resto de canciones da el mismo tempo que antes.
- **La tabla agrupada** («Artistas», o agrupar por álbum o por tono)
  repartía el ancho a partes iguales entre todas las columnas, y el título
  quedaba tan estrecho como el número. Ahora cada columna tiene su ancho,
  como en la tabla sin agrupar.

## 1.14.0 — 2026-09-25

El modo estudio, más cómodo para tocar encima de la canción; la letra con
tiempos, que se quedaba pegada, arreglada; y el `.deb` de Linux, igual que el
`.AppImage`.

### Modo estudio

- **La onda con candado**, puesto de entrada: mientras suena, un clic en la
  onda no mueve la canción y elegir un tramo (o la banderita de un marcador)
  no salta a él. El tramo entra cuando la canción llega; si va por detrás,
  la canción sigue y al acabarse vuelve a él en vez de pasar a la siguiente.
  En pausa, la onda coloca como siempre; las teclas A y B y la lista de
  marcadores siguen moviendo la canción.
- **El tono en tonos**, como lo cuenta un músico (medio tono es un
  semitono): de cuarto en cuarto de tono, de medio en medio o de tono en
  tono. El cuarto de tono sirve para ponerse a la par de una grabación que
  no está afinada a 440 («G +¼»).
- **Metrónomo**: el tempo se escribe a mano con decimales (90.7) y las
  flechas lo mueven de décima en décima; con la canción sonando, el clic a
  mano entra en su pulso. Compases 2/4, 3/4, 4/4, 6/8 y **sin acento**
  (todos los clics iguales). El clic sube hasta el doble y la canción hasta
  un 150 %, sin saturar: todo pasa por un limitador que a volumen normal no
  toca nada.

### Corregido

- **Letra con tiempos**: al seguir la canción, la ficha entera iba subiendo
  línea a línea mientras la letra se quedaba parada en medio (y con las dos
  cosas moviéndose se llegaba a ver letra sobre letra). Ahora solo se mueve
  la caja de la letra, y si se mueve a mano se la deja estar un momento.
- **×2 y ÷2 del metrónomo**: con un tempo puesto a mano no hacían nada, no
  se veían puestos (tampoco la velocidad elegida) y la onda seguía pintando
  la rejilla de antes. Ahora doblan también el tempo a mano, se ven
  encendidos y la onda enseña los pulsos tal como suenan.

### Escritorio en Linux

- El `.deb` se ve como el `.AppImage`: en una sesión Wayland, si hay
  XWayland, la barra de título la pone el escritorio y no GTK (la de GNOME
  desentonaba en KDE), y la ventanita puede colocarse junto al icono de la
  bandeja.
- Las ventanas recuerdan su tamaño y su sitio, pero ya no si estaban
  abiertas: la proyección que se quedó abierta no vuelve a salir al arrancar,
  y la ventana principal cerrada a la bandeja no arranca escondida.
- El DanPlay instalado con el `.deb` quita al arrancar el lanzador suelto (de
  un `.AppImage` o del binario) que lo tapaba en el menú y al abrir
  canciones con doble clic, y esas canciones pasan a abrirse con él. La
  compilación de desarrollo lleva su propio lanzador, «DanPlay (desarrollo)».

## 1.13.0 — 2026-09-25

Una revisión entera del proyecto: la biblioteca sigue al disco, el modo
desarrollo funciona, la CI pasa por primera vez y todas las dependencias,
herramientas y capas están al día.

### La biblioteca sigue al disco

- Lo que se mueve, se borra o se renombra por fuera de la app (el gestor de
  archivos, un disco que se desmonta) se ve solo en 2–3 s. Una carpeta que
  desaparece o vuelve, en menos de 5 s; y un repaso completo cada 10 minutos.
- Al abrir, las carpetas que ya no están apartan sus canciones antes de
  enseñar nada, y la sesión guardada vuelve sin lo que ya no existe (tampoco
  la última canción). Sin nada que enseñar: «No encuentro tu música» o «Tu
  biblioteca está vacía», con la forma de elegir dónde está ahora.
- Nada se pierde: lo que se va se aparta 30 días con su id. Si vuelve (a su
  sitio o a otro), recupera listas, acordes, análisis y notas; y elegir la
  carpeta movida la reconoce y la vuelve a enlazar sin releer nada.
- La cola del reproductor se entera: lo movido sigue sonando desde su sitio
  nuevo y lo borrado sale de la cola.
- Los ids ya no se reutilizan (una canción nueva heredaba las listas de la
  última borrada), y un nombre que no es UTF-8 ya no tumba el escaneo.

### Corregido

- **Núcleo**: el modo estudio no se recuperaba en FLAC/OGG/Opus; las claves de
  IA se escribían sin atomicidad (cortado a medias, se perdían) y podían viajar
  a otra URL al pulsar «Probar»; la base y el historial eran legibles por
  otros usuarios del equipo; respuestas del modelo que no eran un objeto
  daban un 500; varias carreras entre hilos; la letra con marcas de tiempo
  acababa en el USLT y en la hoja del atril; la migración desde «melodia»
  copiaba claves en entornos aislados; consultar la Entrada hacía reaparecer
  vacía una carpeta de música movida.
- **Escritorio**: el audio se colgaba para siempre al saltar con la salida
  muerta (un DAC desenchufado); en Windows, un `&` en una URL o en el nombre
  de una lista ejecutaba órdenes (`cmd /C start`); el núcleo revivido quedaba
  fuera del Job Object; un argumento que no es UTF-8 impedía arrancar; siete
  comandos congelaban la ventana; la transcodificación leía la tubería dentro
  del callback de audio (cortes); el pulso del metrónomo cargaba la canción
  entera en memoria (320 MB por hora; ahora 9); y en Windows el núcleo
  empaquetado se caía nada más arrancar (sin consola, uvicorn no podía
  configurar sus avisos): el instalador no llegaba a funcionar.
- **Interfaz**: el arranque con el núcleo lento dejaba la app vacía para
  siempre; pulsar una fila mientras cargaba descartaba la lista; las notas del
  estudio podían guardarse en otra canción; Enter en «Cancelar» confirmaba
  borrar; la selección múltiple no iba en vistas agrupadas; la lista se
  cortaba en 1000 sin avisar; se repintaba todo 4 veces por segundo mientras
  sonaba; las órdenes del asistente se perdían al cambiar de página.

### Cambiado

- Las tareas largas (escanear, importar, convertir, duplicados, actualizar
  yt-dlp) corren en segundo plano con su progreso: el puente cortaba a los
  60 s y la interfaz daba error con el trabajo aún en marcha.
- yt-dlp se actualiza desde la app (PyPI, con `sha256`) y usa un motor de
  JavaScript (Deno, Node, QuickJS o Bun), que YouTube ya exige.
- Las listas llegan enteras (`count`) y ligeras (sin letras ni acordes).
- Un archivo «Artista - Título» sin etiquetas entra con ese artista.
- Accesibilidad: la biblioteca se recorre con el teclado y los diálogos
  atrapan y devuelven el foco.
- Cada ventana solo puede invocar lo que usa (permisos por ventana), y la
  salida de audio se suelta tras un minuto sin sonar.

### Herramientas y estructura

- **Modo desarrollo**: `./scripts/dev.sh [--prueba CARPETA]`, con el núcleo
  desde el código y datos aislados; convive con DanPlay instalado.
- **CI**: pasa por primera vez; estilo, tipos y cobertura en las tres capas,
  Playwright, comprobación del código de Windows y auditoría de
  dependencias; paquetes de Linux y de Windows al subir una etiqueta, con las
  herramientas del instalador fijadas por versión y `sha256`; Dependabot.
- **Python**: uv con `uv.lock` (y `requirements*.txt` generados, con hashes);
  ruff, basedpyright, pytest-cov e Hypothesis; `api/`, `chat/` y `library/`
  pasan a paquetes; esquema versionado; registro a archivo.
- **Rust**: workspace de Cargo (versión en un sitio), edición 2024, clippy
  pedantic sin avisos, rodio 0.22, `tauri-plugin-opener` y `-log`; `player/` y
  `queue/` en módulos.
- **Interfaz**: vue-router con carga diferida, composables (`useLibrary`,
  `useSelection`, `useSongMenus`, `useChat`…), una sola lista virtual para
  las vistas agrupadas, ESLint 10 sin avisos, Prettier, vue-tsc, Playwright.
- 1.429 pruebas (eran 783).
