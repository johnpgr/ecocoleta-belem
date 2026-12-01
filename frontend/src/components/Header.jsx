import React from 'react';
import { Link, useNavigate } from 'react-router-dom';

function Header() {
  const token = localStorage.getItem('token');
  const navigate = useNavigate();

  const handleLogout = () => {
    localStorage.removeItem('token');
    navigate('/login');
  };

  return (
    <header className="bg-green-600 p-4 text-white">
      <nav className="flex justify-between">
        <Link to="/" className="text-xl font-bold">EcoColeta</Link>
        <div>
          <Link to="/" className="mx-2">Mapa</Link>
          <Link to="/dicas" className="mx-2">Dicas</Link>
          {token ? (
          <>
            <button onClick={handleLogout} className="bg-red-500 px-3 py-1 rounded">Sair</button>
          </>
        ) : (
          <>
            <Link to="/login">Login </Link>
            <Link to="/register"> Cadastro</Link>
          </>
        )}
        </div>
      </nav>
    </header>
  );
}

export default Header;