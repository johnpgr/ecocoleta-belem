from rest_framework import generics, permissions
from rest_framework_simplejwt.views import TokenObtainPairView, TokenRefreshView  # Para autenticação JWT
from .serializers import UserSerializer, PontoColetaSerializer
from .models import PontoColeta
from django.contrib.auth.models import User

# Views para Pontos de Coleta
class PontoColetaListCreateView(generics.ListCreateAPIView):
    queryset = PontoColeta.objects.all()
    serializer_class = PontoColetaSerializer
    permission_classes = [permissions.AllowAny]  # Permite acesso sem autenticação por enquanto

class PontoColetaDetailView(generics.RetrieveUpdateDestroyAPIView):
    queryset = PontoColeta.objects.all()
    serializer_class = PontoColetaSerializer
    permission_classes = [permissions.AllowAny]  # Permite acesso sem autenticação

# Views para Autenticação
class RegisterView(generics.CreateAPIView):
    queryset = User.objects.all()
    serializer_class = UserSerializer
    permission_classes = [permissions.AllowAny]  # Qualquer um pode se registrar
