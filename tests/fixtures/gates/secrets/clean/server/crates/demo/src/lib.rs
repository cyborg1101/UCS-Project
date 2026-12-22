use ums_config::Secret;

pub fn token_header(secret: &Secret<Vec<u8>>) -> &Vec<u8> {
    secret.expose()
}
