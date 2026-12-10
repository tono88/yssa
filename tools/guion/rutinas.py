# Genera assets/progresion/rutinas.ron desde una tabla compacta.
LV=["Lunes","Martes","Miercoles","Jueves","Viernes"]; LS=LV+["Sabado"]; T=LS+["Domingo"]
def t(d,a,b,z,h,si=None,temp=None):
    return (d if isinstance(d,list) else [d],a,b,z,h,si,temp)
P=[
("clara","casa_orla","Marca un ritmo de cuatro tiempos con dos dedos sobre el antebrazo o la baranda. Si lleva a Noa, se mece con ese mismo compás.",[
 t("Domingo",(9,0),(11,0),"galerias_viejas","Cruza las galerías hacia la casa de Edda con Noa atada al pecho; se detiene donde Ari se detiene."),
 t("Domingo",(11,0),(15,0),"casa_edda","Comida del domingo. Ayuda a servir y cuenta los platos sin decirlo."),
 t("Domingo",(15,0),(17,0),"casa_edda_corredor","Duerme a Noa caminando el corredor, de una punta a otra."),
 t("Lunes",(15,30),(16,30),"escuela","Espera en la puerta de la escuela con Noa. Mira hacia la esquina por donde deberías venir."),
 t(LV,(8,0),(13,0),"fuera","Consulta en la clínica: la rueda de los cuatro tiempos, un paciente tras otro."),
 t(["Martes","Jueves"],(15,0),(18,0),"fuera","Consulta de la tarde."),
 t(LV,(13,0),(15,0),"casa_orla","Come de pie con Noa en brazos mientras Orla sirve."),
 t("Sabado",(9,0),(12,0),"fuera","Mercado del sur con Orla. Elige poco y exacto."),
 t("Sabado",(16,0),(18,0),"barrio_luz","Pasea a Noa por el barrio de la luz antes de que refresque."),
 t("Sabado",(16,0),(18,30),"casa_orla","En Condensación alta no sale: seca ropa junto a la estufa con Noa en la cadera.",None,["condensacion_alta"]),
 t(T,(19,0),(21,0),"casa_orla","Baña a Noa y acuesta a Ari. Después se sienta un rato con la luz apagada."),
]),
("noa","casa_orla","Abre y cierra la mano en el aire; se queda mirando un punto donde no hay nada y de pronto se ríe.",[
 t("Domingo",(9,0),(11,0),"galerias_viejas","Atada al pecho de Clara, mira las luces del techo de la galería."),
 t("Domingo",(11,0),(17,0),"casa_edda","En brazos de quien toque. Edda es la que más tarda en devolverla."),
 t("Lunes",(15,30),(16,30),"escuela","Con Clara, en la puerta de la escuela."),
 t("Sabado",(16,0),(18,0),"barrio_luz","De paseo con Clara."),
]),
("ari","casa_orla","Enrolla y desenrolla el cordel en la mano, y cuenta los nudos con el pulgar moviendo los labios.",[
 t("Sabado",(8,0),(18,0),"terreno","Sábado de medir. Llega antes que tú, saca el cordel y espera junto al brote."),
 t("Domingo",(9,0),(11,0),"galerias_viejas","Va delante por las galerías y toca la mano pintada al pasar."),
 t("Domingo",(11,0),(15,0),"casa_edda","Comida del domingo. Pone los cubiertos y pregunta lo que nadie pregunta."),
 t("Domingo",(15,0),(17,0),"casa_edda_fondo","Juega con los guerreros en el fondo de la casa de Edda."),
 t(LV,(8,0),(15,30),"escuela","En clase."),
 t(LV,(15,30),(16,30),"escuela","Sentado junto a la puerta, con los zapatos puestos y la mochila en las rodillas."),
 t("Miercoles",(16,30),(18,30),"grietas_norte","Sube con Joel a la grieta. Los niños de allí le enseñan qué líneas se pisan.",'Hizo("bomba_grieta")'),
 t(["Martes","Jueves"],(16,30),(18,0),"taller","Ordena tornillos por paso de rosca en tu taller, estés o no.",'Hizo("llego_a_tiempo_escuela")'),
 t(LV,(16,30),(19,0),"casa_orla","Tareas en la mesa de Orla y batallas de guerreros en el suelo."),
 t(T,(19,0),(20,30),"casa_orla","Cena y cama. Deja el cordel colgado donde lo vea al despertar."),
]),
("edda","casa_edda","Alisa el mantel con la palma y endereza una silla que ya estaba derecha.",[
 t("Domingo",(7,0),(11,0),"casa_edda","Cocina desde temprano para más gente de la que viene."),
 t("Domingo",(11,0),(15,0),"casa_edda","Comida del domingo. Sirve, pregunta si comiste y no se sienta hasta el final."),
 t("Domingo",(15,0),(17,0),"casa_edda_corredor","Recoge despacio. La última silla la deja donde estaba."),
 t(LS,(7,0),(9,0),"casa_edda_fondo","Riega y revisa los frascos del fondo."),
 t(["Martes","Viernes"],(10,0),(12,0),"fuera","Compra en el mercado del sur. Regatea por costumbre, no por necesidad."),
 t("Jueves",(16,0),(18,0),"casa_orla","Visita a Noa en casa de Orla. Trae algo envuelto en un trapo."),
 t(LS,(13,0),(14,0),"casa_edda","Come sola. Pone dos platos."),
 t(LS,(18,0),(20,0),"casa_edda_corredor","Se sienta en el corredor a ver correrse la luz. Tararea algo que no se acaba."),
 t(LS,(18,0),(20,0),"casa_edda","En Vísperas no sale al corredor: cose junto a la lámpara.",None,["visperas"]),
]),
("joel","grietas_norte","Hace y deshace un nudo con una sola mano sin mirarlo; se apoya en la pared con el hombro y mira hacia arriba, a las marcas.",[
 t("Sabado",(9,0),(12,0),"terreno","Acompaña a Ari a medir cuando tú no vas. Le hace el nudo.",'Hizo("ari_sembro_solo")'),
 t("Domingo",(11,0),(15,0),"casa_edda","Comida del domingo. Llega con polvo de la grieta y se lava en el fondo."),
 t("Domingo",(15,0),(16,0),"casa_edda_fondo","Arregla algo de la casa de Edda que nadie le pidió."),
 t(LS,(7,0),(12,0),"grietas_norte","Revisa rutas y cuerdas, terraza por terraza. Lee la pared antes de pisar."),
 t(LV,(12,0),(13,0),"grieta_bomba","Come con la cuadrilla junto a la bomba."),
 t(LV,(13,0),(17,0),"grietas_norte","Baja encargos a los de las terrazas altas y sube lo que piden."),
 t(["Martes","Jueves"],(18,0),(20,0),"comedor_viejo_camino","Cena en el comedor del Viejo Camino. Se sienta de cara a la puerta."),
 t(LV,(13,0),(17,0),"grieta_bomba","En Condensación alta se queda abajo, midiendo hasta dónde sube el agua.",None,["condensacion_alta"]),
]),
("emil","instituto_estacionamiento","Gira el anillo en el dedo con el pulgar; levanta la taza, descubre que está vacía y la vuelve a dejar exactamente sobre su marca.",[
 t("Jueves",(16,0),(18,0),"mirador","Jueves de mirador. Sube con su taza y cuenta las copas de nuevo."),
 t("Domingo",(11,0),(15,0),"mirador","Mientras los demás comen, cuenta. Manda la cifra a quien no la pidió."),
 t(["Lunes","Miercoles","Viernes"],(21,0),(24,0),"mirador","Expone placas de noche, cuando nadie cruza la pasarela."),
 t(LV,(8,30),(9,0),"instituto_estacionamiento","Llega al instituto con la taza en la mano y el abrigo mal puesto."),
 t(LV,(9,0),(13,0),"fuera","Pelea presupuesto en la dirección o da clase; depende de quién lo encuentre primero."),
 t(LV,(13,0),(14,0),"instituto_estacionamiento","Come de pie junto a la entrada, leyendo."),
 t(LV,(14,0),(18,0),"archivo","Revisa placas viejas en una mesa del archivo que Ilse le presta a regañadientes.",'Hizo("archivo_ilse")'),
 t("Sabado",(10,0),(13,0),"mirador","Limpia el visor y compara la placa de hoy con la de hace dos semanas."),
]),
("ilse","archivo","Golpea el canto de los legajos contra la mesa para cuadrarlos; se sube las mangas antes de leer.",[
 t(LV,(8,0),(13,0),"archivo","Abre el archivo, atiende préstamos y fecha lo que entra."),
 t(LV,(13,0),(14,0),"instituto_estacionamiento","Come al sol en la entrada, con un legajo cerrado al lado."),
 t(["Lunes","Miercoles"],(14,0),(18,0),"archivo_tercer_sotano","Baja al tercer sótano a copiar lo que se está borrando."),
 t(["Martes","Jueves","Viernes"],(14,0),(18,0),"archivo","Pasa a tabla lo copiado: año, testigo, lugar. Sin adjetivos."),
 t("Sabado",(9,0),(12,0),"galerias_viejas","Calca escrituras de las paredes de las galerías, para ella."),
 t("Sabado",(9,0),(12,0),"archivo","En Condensación alta las galerías se mojan: ese sábado ventila legajos.",None,["condensacion_alta"]),
 t("Domingo",(16,0),(18,0),"fuera","Único rato sin papel: se sienta en la plaza a no leer."),
]),
("orla","casa_orla","Cuenta con los dedos contra el pulgar, como sumando precios; huele lo que tiene en la olla.",[
 t(LS,(6,0),(9,0),"casa_orla","Cocina para vender: tres ollas, una cuenta en la cabeza."),
 t(LV,(11,0),(13,30),"barrio_luz","Vende comida desde el vehículo en el barrio de la luz. Sabe quién paga y quién no puede."),
 t("Sabado",(9,0),(12,0),"fuera","Mercado del sur con Clara. Discute cada precio y gana casi siempre."),
 t(LV,(8,0),(11,0),"casa_orla","Cuida a Noa mientras Clara está en la clínica."),
 t(LV,(15,0),(18,0),"casa_orla","Lava ollas con Noa en una manta al lado. Le habla de precios."),
 t("Domingo",(11,0),(15,0),"casa_orla","El domingo la casa se queda sola con ella. Come despacio, por una vez."),
 t(T,(19,0),(21,0),"casa_orla","Hace las cuentas del día en la mesa, cuando los niños duermen."),
]),
("kai","casa_orla","Se acerca un aparato pequeño al oído y lo sacude con suavidad.",[
 t(LV,(9,0),(13,0),"barrio_luz","Arregla aparatos a domicilio en el barrio de la luz. Escucha antes de abrir."),
 t(LV,(15,0),(18,0),"casa_orla","En su mesa del corredor, con algo desarmado y las piezas en fila."),
 t("Miercoles",(16,0),(18,0),"taller","Pasa por tu taller a pedir prestada una herramienta. La devuelve siempre."),
 t("Sabado",(8,0),(12,0),"casa_orla","Revisa la caja de fusibles y lo que la casa fue rompiendo en la semana."),
 t("Domingo",(10,0),(13,0),"barrio_luz","Camina sin rumbo por el barrio. Se para donde algo zumba mal."),
]),
("aron","carpinteria","Pasa la mano a favor de la veta y se queda quieto de verdad: es el único cuyo reposo casi no tiene gesto.",[
 t(LS,(7,0),(12,0),"carpinteria","Trabaja la madera sin máquina. Mide una vez y espera antes de cortar."),
 t(LS,(12,0),(13,0),"carpinteria_sala","La hora del silencio: sentado en la sala, sin herramienta en la mano."),
 t(LS,(13,0),(18,0),"carpinteria","Lija, encola, deja secar. No apura nada."),
 t("Domingo",(9,0),(11,0),"terreno_base_arbol","Se sienta al pie del grande. No hace nada que se pueda anotar."),
 t("Domingo",(15,0),(18,0),"carpinteria_sala","Afila despacio para la semana."),
 t(LS,(13,0),(18,0),"carpinteria_sala","En Condensación alta la madera no seca fuera: trabaja en la sala, con la puerta cerrada.",None,["condensacion_alta"]),
]),
("bruno","taller","Saluda con la mano a alguien que pasa, aunque no pase nadie; revisa la libreta de encargos.",[
 t(LV,(8,0),(13,0),"taller","Atiende el mostrador del taller y acepta un encargo más de los que caben."),
 t(LV,(13,0),(14,0),"comedor_viejo_camino","Come rápido en el Viejo Camino y vuelve con un cliente nuevo."),
 t(LV,(14,0),(18,0),"taller","Repara lo que prometió para hoy y apunta lo que prometió para mañana."),
 t("Sabado",(8,0),(13,0),"taller","Abre el sábado aunque nadie se lo pida."),
 t("Viernes",(18,0),(20,0),"comedor_viejo_camino","Cierra la semana en el comedor, contando encargos en voz alta."),
]),
("mara","estacion_bombeo","Apoya la palma abierta en la máquina o la pared más cercana y escucha con la cabeza ladeada.",[
 t(LS,(6,0),(14,0),"estacion_bombeo","Turno en la estación. Recorre los tableros con la mano antes de leerlos."),
 t(LV,(14,0),(15,0),"comedor_viejo_camino","Come en el Viejo Camino, de espaldas a la conversación."),
 t(["Martes","Jueves"],(20,0),(24,0),"estacion_bombeo","Guardia de noche. Anota lo que la máquina hace cuando nadie mira."),
 t("Domingo",(8,0),(10,0),"estacion_bombeo","Pasa aunque no le toque, a oír cómo suena."),
 t(LV,(15,0),(18,0),"estacion_bombeo","En Condensación alta dobla turno: el nivel sube y alguien tiene que estar.",None,["condensacion_alta"]),
]),
("erik","fuera","Empieza a levantar la mano para decir algo y la baja; se mira la muñeca donde ya no lleva reloj.",[
 t(LS,(8,0),(10,0),"lindero","Camina por el lindero hasta la piedra y vuelve. Siempre el mismo trecho."),
 t(T,(12,0),(14,0),"comedor_viejo_camino","Come en el Viejo Camino, en la mesa del fondo, hasta que cambian el turno."),
 t("Jueves",(11,0),(12,0),"comedor_viejo_camino","Llega antes de la hora y pide dos tazas."),
 t("Domingo",(15,0),(17,0),"lindero","El domingo camina más lejos. No pasa por la calle de Edda."),
]),
("vera","fuera","Muerde la tapa del lápiz, escribe dos palabras en el cuaderno y tacha una.",[
 t("Domingo",(11,0),(15,0),"casa_edda","Comida del domingo. Llega con el cuaderno y lo deja boca abajo junto al plato."),
 t("Domingo",(15,0),(16,30),"casa_edda_fondo","Juega con Ari en el fondo: hace de monstruo y pierde a propósito."),
 t("Jueves",(16,0),(18,0),"mirador","Sube con Emil los jueves. Apunta lo que él dice y lo que no.",'Hizo("ev_emil_se_acerca")'),
 t("Sabado",(10,0),(12,0),"archivo","Busca en el archivo algo que no le dice a Ilse qué es."),
 t(LV,(8,30),(9,0),"instituto_estacionamiento","Entra al instituto leyendo, sin mirar por dónde pisa."),
]),
]
def ron():
    o=["""// Rutinas diarias del elenco (hito de profundidad: vida en el Valle). Datos del guion; explicación en LEEME.md.
// Dónde está y qué hace cada personaje con nombre cuando no lo reclama una cita del guion.
// Reglas: (1) las citas mandan: si una escena o un evento disponible lo necesita en otro sitio, está allí;
// (2) entre los tramos que cumplen día, hora, `si` y temporada gana el que tenga temporada, y luego el primero;
// (3) si ningún tramo aplica, está en su `casa`, en reposo; de 0:00 a 6:00 duerme en ella;
// (4) zona "fuera" = en un sitio que el mapa aún no pinta (lo dice `hace`): el personaje no se ve.
Rutinas(
    circulo: 0,
    // Nombres de temporada de la biblia, sin validar por Ana. El motor puede ignorarlas mientras no existan.
    temporadas: ["luz_nueva", "condensacion_alta", "seca", "visperas"],
    personajes: ["""]
    for q,casa,rep,tr in P:
        o.append(f'        Rutina(quien: "{q}", casa: "{casa}",\n            reposo: "{rep}",\n            tramos: [')
        for d,a,b,z,h,si,temp in tr:
            x=f'                Tramo(dias: [{", ".join(d)}], desde: ({a[0]}, {a[1]}), hasta: ({b[0]}, {b[1]}), zona: "{z}", hace: "{h}"'
            if si: x+=f', si: {si}'
            if temp: x+=', temporadas: ['+", ".join(f'"{k}"' for k in temp)+']'
            o.append(x+'),')
        o.append('            ]),')
    o.append('    ],\n)\n')
    return "\n".join(o)
if __name__=="__main__":
    import sys,re
    open(sys.argv[1],'w').write(ron())
    v=open(sys.argv[2]).read()
    zonas=set(re.findall(r'Zona\(id: "([a-z_]+)"',v))|{"fuera"}
    def en(q,dia,h):
        for qq,casa,_,tr in P:
            if qq!=q: continue
            for d,a,b,z,_,si,temp in tr:
                if temp: continue
                if dia in d and a<=h<b: return z,si
            return casa,None
    for q,casa,_,tr in P:
        assert casa in zonas,casa
        for d,a,b,z,h,si,temp in tr:
            assert z in zonas,(q,z); assert a<b,(q,a,b); assert '"' not in h
    # Citas semanales del guion: quien hace falta está donde hace falta.
    assert en("ari","Sabado",(9,0))[0]=="terreno"
    assert en("ari","Lunes",(16,0))[0]=="escuela"
    for q in ("clara","noa","ari","edda","joel"): assert en(q,"Domingo",(13,0))[0]=="casa_edda",q
    assert en("emil","Jueves",(17,0))[0]=="mirador"
    assert en("ilse","Martes",(10,0))[0]=="archivo"
    print("ok",sum(len(p[3]) for p in P),"tramos")
