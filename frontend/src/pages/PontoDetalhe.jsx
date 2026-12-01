import React from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import axios from 'axios';
import { MapPinIcon, ClockIcon, GlobeEuropeAfricaIcon, InformationCircleIcon } from '@heroicons/react/24/outline';  // Ícones do Heroicons

function PontoDetalhe() {
  const { id } = useParams();
  const navigate = useNavigate();
  const [ponto, setPonto] = React.useState(null);
  const [loading, setLoading] = React.useState(true);
  const [error, setError] = React.useState('');

  React.useEffect(() => {
    const fetchPonto = async () => {
      try {
        const response = await axios.get(`http://127.0.0.1:8000/api/pontos/${id}/`);
        setPonto(response.data);
        setLoading(false);
      } catch (err) {
        setError('Erro ao carregar os detalhes do ponto');
        setLoading(false);
        console.error(err);
      }
    };
    fetchPonto();
  }, [id]);

  if (loading) return <p className="p-4 text-center text-gray-700 flex items-center justify-center"><InformationCircleIcon className="h-6 w-6 mr-2" /> Carregando...</p>;
  if (error) return <p className="p-4 text-center text-red-500 flex items-center justify-center"><InformationCircleIcon className="h-6 w-6 mr-2" /> {error}</p>;
  if (!ponto) return <p className="p-4 text-center text-gray-700 flex items-center justify-center"><InformationCircleIcon className="h-6 w-6 mr-2" /> Ponto não encontrado.</p>;

  return (
    <div className="p-4 flex justify-center items-center min-h-screen bg-gray-100">
      <div className="max-w-md w-full bg-white shadow-xl rounded-xl p-6 border border-green-200">
        <h1 className="text-3xl font-bold mb-6 text-green-700 flex items-center"><MapPinIcon className="h-8 w-8 mr-2" /> Detalhes do Ponto: {ponto.nome}</h1>
        <div className="space-y-6">
          <div className="flex items-center">
            <MapPinIcon className="h-6 w-6 mr-2 text-green-500" />
            <p className="text-gray-600"><strong>Localização:</strong> {ponto.localizacao}</p>
          </div>
          <div className="flex items-center">
            <GlobeEuropeAfricaIcon className="h-6 w-6 mr-2 text-green-500" />
            <p className="text-gray-600"><strong>Latitude:</strong> {ponto.latitude}</p>
          </div>
          <div className="flex items-center">
            <GlobeEuropeAfricaIcon className="h-6 w-6 mr-2 text-green-500" />
            <p className="text-gray-600"><strong>Longitude:</strong> {ponto.longitude}</p>
          </div>
          <div className="flex items-center">
            <ClockIcon className="h-6 w-6 mr-2 text-green-500" />
            <p className="text-gray-600"><strong>Horários de Funcionamento:</strong> {ponto.horarios}</p>
          </div>
          <div className="flex items-center">
            <InformationCircleIcon className="h-6 w-6 mr-2 text-green-500" />
            <p className="text-gray-600"><strong>Descrição:</strong> {ponto.descricao}</p>
          </div>
        </div>
        <button
          onClick={() => navigate('/')}
          className="mt-8 bg-green-600 text-white py-2 px-6 rounded-lg hover:bg-green-700 transition duration-300 flex items-center justify-center"
        >
          Voltar para o Mapa
        </button>
      </div>
    </div>
  );
}

export default PontoDetalhe;