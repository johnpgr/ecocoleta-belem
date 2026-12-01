import React from 'react';
import { BrowserRouter as Router, Routes, Route } from 'react-router-dom';
import Header from './components/Header';
import Footer from './components/Footer';
import Login from './pages/Login';
import Mapa from './pages/Mapa';
import Dicas from './pages/Dicas';
import PontoDetalhe from './pages/PontoDetalhe';
import Register from './pages/Register';

function App() {
  return (
    <Router>
      <div className="flex flex-col min-h-screen bg-gray-100">
        <Header />
        <main className="flex-grow p-4">
          <Routes>
            <Route path="/" element={<Mapa />} />
            <Route path="/login" element={<Login />} />
            <Route path="/dicas" element={<Dicas />} />
            <Route path="/ponto/:id" element={<PontoDetalhe />} />
            <Route path="/register" element={<Register />} />
          </Routes>
        </main>
        <Footer />
      </div>
    </Router>
  );
}

export default App;