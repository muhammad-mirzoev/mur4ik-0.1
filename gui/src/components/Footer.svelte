<script>
    let current_year = new Date().getFullYear();
</script>

<footer id="footer">
    <p>© {current_year} Мурзик (Mur4ik) — офлайн-голосовой ассистент</p>
    <p style="margin-top: 5px;margin-bottom: 15px;">
        Основан на проекте Jarvis © Abraham Tugalov
        (<a href="https://github.com/Priler/jarvis" target="_blank">github.com/Priler/jarvis</a>),
        лицензия <a href="https://creativecommons.org/licenses/by-nc-sa/4.0/" target="_blank">CC BY-NC-SA 4.0</a>.
    </p>
</footer>

<style lang="scss">
    #footer {
        text-align: center;
        color: #565759;
        font-size: 12px;
        font-weight: bold;
        line-height: 1.7em;
        margin-top: 15px;

        p {
            margin: 0;
            padding: 0;
        }

        a {
            color: #185876;
            text-decoration: none;
            transition: opacity .5s;

            &:hover {
                color: #2A9CD0;
            }
        }
    }
</style>
