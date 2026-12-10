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
 t(LV,(8,0),(13,0),"clinica_sur","Consulta en la clínica: la rueda de los cuatro tiempos, un paciente tras otro."),
 t(["Martes","Jueves"],(15,0),(18,0),"clinica_sur","Consulta de la tarde."),
 t(LV,(13,0),(15,0),"casa_orla","Come de pie con Noa en brazos mientras Orla sirve."),
 t("Sabado",(9,0),(12,0),"mercado_sur","Mercado del sur con Orla. Elige poco y exacto."),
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
 t(["Martes","Viernes"],(10,0),(12,0),"mercado_sur","Compra en el mercado del sur. Regatea por costumbre, no por necesidad."),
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
 t(LV,(9,0),(13,0),"direccion","Pelea presupuesto en la dirección o da clase; depende de quién lo encuentre primero."),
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
 t("Domingo",(16,0),(18,0),"plaza_mayor","Único rato sin papel: se sienta en la plaza a no leer."),
]),
]
def ron():
    o=["""// Rutinas diarias del elenco (hito de profundidad: vida en el Valle). Datos del guion; explicación en LEEME.md.
// Dónde está y qué hace cada personaje con nombre cuando no lo reclama una cita del guion.
// Reglas: (1) las citas mandan: si una escena o un evento disponible lo necesita en otro sitio, está allí;
// (2) entre los tramos que cumplen día, hora, `si` y temporada gana el que tenga temporada, y luego el primero;
// (3) si ningún tramo aplica, está en su `casa`, en reposo; de 0:00 a 6:00 duerme en ella;
// (4) una zona que el mapa aún no pinta deja al personaje fuera de la vista, no parado en la puerta.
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
    zonas=set(re.findall(r'"([a-z_]+)"',v))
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
