import React, { useState, useEffect } from 'react';
import axios from 'axios';
import { MapContainer, TileLayer, Marker, Popup } from 'react-leaflet';
import 'leaflet/dist/leaflet.css';  // Estilos para o mapa

function Mapa() {
  const [pontos, setPontos] = useState([]);

  useEffect(() => {
    const fetchPontos = async () => {
      try {
        const response = await axios.get('http://127.0.0.1:8000/api/pontos/');
        setPontos(response.data);  // Define os pontos recebidos da API
      } catch (err) {
        console.error('Erro ao buscar pontos:', err);
      }
    };
    fetchPontos();
  }, []);

  return (
    <div className="p-4">
      <h1 className="text-2xl font-bold mb-4">Mapa de Belém</h1>
      <MapContainer center={[-1.4558, -48.5034]} zoom={12} style={{ height: '500px', width: '100%' }}>
        <TileLayer
          url="https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png"
          attribution='&copy; <a href="https://osm.org/copyright">OpenStreetMap</a> contributors'
        />
        {pontos.map((ponto) => (
          <Marker key={ponto.id} position={[ponto.latitude, ponto.longitude]}>
            <Popup>
                <strong>{ponto.nome}</strong> <br />
                <a href={`/ponto/${ponto.id}`} className="text-blue-600">Ver Detalhes</a>
            </Popup>
          </Marker>
        ))}
      </MapContainer>
    </div>
  );
}

export default Mapa;