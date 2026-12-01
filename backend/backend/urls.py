from django.contrib import admin
from django.urls import path, include  # Importe 'include'
from rest_framework_simplejwt.views import TokenObtainPairView, TokenRefreshView

urlpatterns = [
    path('admin/', admin.site.urls),
    path('api/', include('api.urls')),  # Inclui as URLs do app 'api'
    path('api/token/', TokenObtainPairView.as_view(), name='token_obtain_pair'),  # Endpoint para login (obter token)
    path('api/token/refresh/', TokenRefreshView.as_view(), name='token_refresh'),  # Endpoint para refresh de token
]